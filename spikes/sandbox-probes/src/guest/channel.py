# Runs inside the VM. argv[1]: {"connections", "up", "down"}, sizes in bytes.
# Every connection sends `up` bytes, then reads until the Mac closes it.
# Prints one JSON line: the hashes of both directions and the time of the reads.
import hashlib
import json
import os
import socket
import struct
import sys
import threading
import time

ORDER = json.loads(sys.argv[1])
COUNT, UP, DOWN = ORDER["connections"], ORDER["up"], ORDER["down"]
CHUNK = 64 * 1024
LIMIT = 120

barrier = threading.Barrier(COUNT)
results = [None] * COUNT
first_byte = [None] * COUNT
last_byte = [None] * COUNT


def send(sock):
    noise = os.urandom(CHUNK - 8)
    digest, left, number = hashlib.sha256(), UP, 0
    while left:
        part = (struct.pack(">Q", number) + noise)[:left]
        digest.update(part)
        sock.sendall(part)
        left -= len(part)
        number += 1
    return digest.hexdigest()


def receive(sock, index):
    digest, length = hashlib.sha256(), 0
    while data := sock.recv(CHUNK):
        if first_byte[index] is None:
            first_byte[index] = time.monotonic()
        digest.update(data)
        length += len(data)
    last_byte[index] = time.monotonic()
    return digest.hexdigest(), length


def work(index):
    result = {"index": index, "error": None}
    results[index] = result
    try:
        with socket.socket(socket.AF_VSOCK, socket.SOCK_STREAM) as sock:
            sock.settimeout(LIMIT)
            sock.connect((2, 5000))
            sock.sendall(struct.pack(">3Q", index, UP, DOWN))
            barrier.wait(LIMIT)
            result["sent"] = send(sock)
            result["received"], result["length"] = receive(sock, index)
    except (OSError, threading.BrokenBarrierError) as error:
        result["error"] = repr(error)


threads = [threading.Thread(target=work, args=(i,)) for i in range(COUNT)]
for thread in threads:
    thread.start()
for thread in threads:
    thread.join()
finished = all(first_byte) and all(last_byte)
seconds = max(last_byte) - min(first_byte) if finished else None
print(json.dumps({"results": results, "down_seconds": seconds}))
