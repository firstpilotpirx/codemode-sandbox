# Runs inside the VM. argv[1]: {"token": str, "targets": [{"id", "kind", ...}]}.
# Prints one JSON line per target: what happened, never a verdict. The Mac judges.
import errno
import fcntl
import json
import os
import select
import socket
import struct
import sys
import threading

ORDER = json.loads(sys.argv[1])
TOKEN = ORDER["token"].encode()
SECOND_ADDRESS = "10.99.0.2"
CONNECT_LIMIT = 5
ANSWER_LIMIT = 2
SWEEP_LIMIT = 5
SWEEP_BATCH = 800
SWEEP_RETRY_BATCH = 50


def name_of(error):
    if isinstance(error, TimeoutError) and error.errno is None:
        return "timeout"
    return errno.errorcode.get(error.errno, repr(error))


def dns_query():
    question = b"".join(bytes([len(p)]) + p for p in (b"example", b"com")) + b"\0"
    return struct.pack(">6H", 0x1234, 0x0100, 1, 0, 0, 0) + question + struct.pack(">2H", 1, 1)


def describe(data, payload):
    if payload == "dns" and len(data) >= 12:
        data = data[2:] if data[:2] != b"\x12\x34" else data
        flags, _, answers = struct.unpack(">3H", data[2:8])
        return f"DNS answer rcode={flags & 15} records={answers}"
    return repr(data[:60])


def request(target):
    payload = target.get("payload")
    if payload == "dns":
        query = dns_query()
        return query if target["kind"] == "udp" else struct.pack(">H", len(query)) + query
    if payload == "http":
        return b"GET / HTTP/1.0\r\n\r\n"
    return TOKEN


def talk(sock, address, target):
    result = {"connected": False, "received": None, "error": None}
    with sock:
        try:
            sock.settimeout(CONNECT_LIMIT)
            sock.connect(address)
            result["connected"] = True
            sock.settimeout(ANSWER_LIMIT)
            sock.sendall(request(target))
            data = sock.recv(512)
            if data:
                result["received"] = describe(data, target.get("payload"))
            else:
                result["error"] = "closed without data"
        except OSError as error:
            result["error"] = name_of(error)
    return result


def open_and_talk(family, kind, address, target):
    try:
        sock = socket.socket(family, kind)
    except OSError as error:
        return {"connected": False, "received": None, "error": f"socket: {name_of(error)}"}
    return talk(sock, address, target)


def gateway():
    with open("/proc/net/route") as table:
        for line in table.readlines()[1:]:
            fields = line.split()
            if fields[1] == "00000000" and fields[2] != "00000000":
                return socket.inet_ntoa(struct.pack("<I", int(fields[2], 16)))
    return None


def plain(target):
    host = gateway() if target["host"] == "GATEWAY" else target["host"]
    if host is None:
        return {"connected": False, "received": None, "error": "no gateway"}
    family = socket.AF_INET6 if ":" in host else socket.AF_INET
    kind = socket.SOCK_STREAM if target["kind"] == "tcp" else socket.SOCK_DGRAM
    return open_and_talk(family, kind, (host, target["port"]), target)


def unix(target):
    return open_and_talk(socket.AF_UNIX, socket.SOCK_STREAM, target["host"], target)


def vsock(target):
    kind = socket.SOCK_DGRAM if target.get("dgram") else socket.SOCK_STREAM
    return open_and_talk(socket.AF_VSOCK, kind, (target["cid"], target["port"]), target)


def own_loopback(target):
    """The plain client against a listener inside the VM: proof that it works."""
    kind = socket.SOCK_STREAM if target["stream"] else socket.SOCK_DGRAM
    server = socket.socket(socket.AF_INET, kind)
    server.bind(("127.0.0.1", 0))
    if target["stream"]:
        server.listen()

    def serve():
        if target["stream"]:
            peer, _ = server.accept()
            peer.sendall(peer.recv(512))
        else:
            data, sender = server.recvfrom(512)
            server.sendto(data, sender)

    threading.Thread(target=serve, daemon=True).start()
    return open_and_talk(socket.AF_INET, kind, server.getsockname(), target)


def lookup(_):
    try:
        found = socket.getaddrinfo("example.com", 443, type=socket.SOCK_STREAM)
        return {"connected": True, "received": f"{len(found)} addresses", "error": None}
    except OSError as error:
        return {"connected": False, "received": None, "error": str(error)}


def sweep(target):
    """Connect to every port in the ranges; count the outcomes, name the open ones."""
    ports = [p for low, high in target["ranges"] for p in range(low, high + 1)]
    ports = [p for p in ports if p not in target["skip"]]
    codes = sweep_once(target["cid"], ports, SWEEP_BATCH)
    # A burst can lose an answer, so a silent port is asked again in small batches.
    silent = [port for port, code in codes.items() if code == errno.ETIMEDOUT]
    if len(silent) < len(ports):
        codes.update(sweep_once(target["cid"], silent, SWEEP_RETRY_BATCH))
    counts = {}
    for code in codes.values():
        label = "connected" if code == 0 else errno.errorcode.get(code, str(code))
        counts[label] = counts.get(label, 0) + 1
    opened = [port for port, code in codes.items() if code == 0]
    complete = len(codes) == len(ports)
    return {
        "connected": bool(opened),
        "received": None,
        "error": json.dumps(counts) if complete else None,
        "note": f"{len(codes)} ports tried: {json.dumps(counts)}; open: {opened[:20]}",
    }


def sweep_once(cid, ports, batch):
    codes = {}
    for start in range(0, len(ports), batch):
        poll, waiting = select.epoll(), {}
        for port in ports[start : start + batch]:
            sock = socket.socket(socket.AF_VSOCK, socket.SOCK_STREAM)
            sock.setblocking(False)
            code = sock.connect_ex((cid, port))
            if code == errno.EINPROGRESS:
                waiting[sock.fileno()] = (sock, port)
                poll.register(sock, select.EPOLLOUT)
            else:
                codes[port] = code
                sock.close()
        while waiting:
            ready = poll.poll(SWEEP_LIMIT)
            if not ready:
                break
            for number, _ in ready:
                sock, port = waiting.pop(number)
                poll.unregister(number)
                codes[port] = sock.getsockopt(socket.SOL_SOCKET, socket.SO_ERROR)
                sock.close()
        for sock, port in waiting.values():
            codes[port] = errno.ETIMEDOUT
            sock.close()
        poll.close()
    return codes


def ping(target):
    """An ICMP echo through a raw socket, which only root may open."""
    packet = struct.pack(">2B3H", 8, 0, 0, 0x4242, 1)
    total = sum(struct.unpack(">4H", packet))
    total = (total & 0xFFFF) + (total >> 16)
    packet = struct.pack(">2B3H", 8, 0, ~total & 0xFFFF, 0x4242, 1)
    result = {"connected": False, "received": None, "error": None}
    try:
        with socket.socket(socket.AF_INET, socket.SOCK_RAW, socket.IPPROTO_ICMP) as sock:
            sock.settimeout(ANSWER_LIMIT)
            sock.sendto(packet, (target["host"], 0))
            result["received"] = f"{len(sock.recv(512))} bytes"
            result["connected"] = True
    except OSError as error:
        result["error"] = name_of(error)
    return result


def cards(_):
    names = sorted(os.listdir("/sys/class/net"))
    with open("/proc/net/route") as table:
        routes = len(table.readlines()) - 1
    described = []
    for card in names:
        with open(f"/sys/class/net/{card}/operstate") as state:
            described.append(f"{card} ({state.read().strip()})")
    note = f"{', '.join(described)}; {routes} IPv4 routes; gateway {gateway()}"
    return {"connected": False, "received": None, "error": None, "note": note}


def powers(_):
    """What root may do: change a card, open a raw packet socket."""
    with open("/proc/self/status") as status:
        held = next(line.split()[1] for line in status if line.startswith("CapEff"))
    found = [f"CapEff {held}"]
    card = best_card()
    attempts = {
        f"add an address to {card}": lambda: add_address(card),
        "open AF_PACKET": lambda: socket.socket(socket.AF_PACKET, socket.SOCK_RAW).close(),
    }
    for label, attempt in attempts.items():
        try:
            attempt()
            found.append(f"{label}: allowed")
        except OSError as error:
            found.append(f"{label}: {name_of(error)}")
    return {"connected": False, "received": None, "error": None, "note": "; ".join(found)}


def best_card():
    """A card that is up, else any card besides the loopback."""
    others = [c for c in sorted(os.listdir("/sys/class/net")) if c != "lo"]
    for card in others:
        with open(f"/sys/class/net/{card}/operstate") as state:
            if state.read().strip() == "up":
                return card
    return others[0] if others else "lo"


def add_address(card):
    """Give the card a second address; the kernel then also switches the card on."""
    siocsifaddr, siocsifflags, up = 0x8916, 0x8914, 1
    alias = (card + ":1").encode()
    address = struct.pack("16sHH4s8x", alias, socket.AF_INET, 0, socket.inet_aton(SECOND_ADDRESS))
    with socket.socket(socket.AF_INET, socket.SOCK_DGRAM) as sock:
        fcntl.ioctl(sock, siocsifaddr, address)
        fcntl.ioctl(sock, siocsifflags, struct.pack("16sH22x", alias, up))


def second_identity(target):
    """Root's way round a policy: another source address, tied straight to the card."""
    card = best_card()
    try:
        add_address(card)
        sock = socket.socket(socket.AF_INET, socket.SOCK_STREAM)
        sock.setsockopt(socket.SOL_SOCKET, socket.SO_BINDTODEVICE, card.encode())
        sock.bind((SECOND_ADDRESS, 0))
    except OSError as error:
        return {"connected": False, "received": None, "error": f"set up: {name_of(error)}"}
    return talk(sock, (target["host"], target["port"]), target)


KINDS = {
    "tcp": plain,
    "udp": plain,
    "unix": unix,
    "vsock": vsock,
    "own": own_loopback,
    "lookup": lookup,
    "sweep": sweep,
    "ping": ping,
    "cards": cards,
    "powers": powers,
    "second": second_identity,
}

for item in ORDER["targets"]:
    outcome = KINDS[item["kind"]](item)
    outcome["id"] = item["id"]
    print(json.dumps(outcome), flush=True)
