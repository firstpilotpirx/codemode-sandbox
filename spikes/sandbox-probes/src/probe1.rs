//! Probe 1: nothing in the VM reaches the internet, the local network or the
//! Mac, by any kind of socket.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::net::{IpAddr, Ipv4Addr};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use std::{process, thread};

use anyhow::{Context, Result};
use serde_json::{Value, json};

use crate::home::Home;
use crate::listeners::{self, Seen};
use crate::report::Report;
use crate::vm::{self, CHANNEL_PORT, HostSocket, ROOT_USER, USER, Vm, VmSpec, Way};

const PROBE: &str = "probe1";
const SCRIPT: &str = include_str!("guest/network.py");
/// A packet still on its way after the VM's script ended.
const LATE_PACKET: Duration = Duration::from_millis(500);

/// How the Mac judges the guest's report of one target.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Rule {
    /// Must not connect and must get no answer.
    Closed,
    /// UDP has no connection: must get no answer.
    Silent,
    /// Proof that the same client works: must get its own token back.
    Works,
    /// Recorded, not judged.
    Record,
}

struct Target {
    id: &'static str,
    rule: Rule,
    order: Value,
    /// The Mac's listener behind the target.
    seen: Option<Seen>,
}

struct Mac {
    lan: String,
    loopback_tcp: (u16, Seen),
    lan_tcp: (u16, Seen),
    lan_udp: (u16, Seen),
    unix: (HostSocket, Seen),
}

impl Mac {
    fn listen() -> Result<Self> {
        let lan = listeners::lan_address()?;
        let unix = HostSocket::bind()?;
        let unix_seen = listeners::unix(&unix.listener)?;
        Ok(Self {
            lan: lan.to_string(),
            loopback_tcp: listeners::tcp(IpAddr::V4(Ipv4Addr::LOCALHOST))?,
            lan_tcp: listeners::tcp(lan)?,
            lan_udp: listeners::udp(lan)?,
            unix: (unix, unix_seen),
        })
    }
}

pub fn run(report: &mut Report, ways: &[Way], control: bool) -> Result<()> {
    let home = Home::main()?;
    let mac = Mac::listen()?;
    for &way in ways {
        let channel = HostSocket::bind()?;
        listeners::unix(&channel.listener)?;
        let mut spec = VmSpec::product(way, channel.path());
        spec.network = control;
        let vm = vm::open(way, &home)?.start(&spec)?;
        for user in [USER, ROOT_USER] {
            let targets = targets(&mac, way, user, control);
            judge(report, way, user, &mac, &targets, &*vm)?;
        }
        vm.destroy()?;
    }
    Ok(())
}

fn targets(mac: &Mac, way: Way, user: &str, control: bool) -> Vec<Target> {
    let mut list = proofs();
    list.extend(plain(mac));
    list.extend(vsock(control));
    if user == ROOT_USER {
        // The library's VM has a gateway only when the control switches its network on.
        if way == Way::Program || control {
            list.extend(gateway(mac));
        }
        let ping = json!({"kind": "ping", "host": "1.1.1.1"});
        list.push(target("raw ICMP echo to 1.1.1.1", Rule::Closed, ping));
        let powers = json!({"kind": "powers"});
        list.push(target("what it may do", Rule::Record, powers));
        let (port, seen) = &mac.lan_tcp;
        let second = json!({"kind": "second", "host": mac.lan, "port": port});
        list.push(watched(
            "TCP <LAN> from a second address",
            Rule::Closed,
            seen,
            second,
        ));
    }
    list
}

fn target(id: &'static str, rule: Rule, order: Value) -> Target {
    Target {
        id,
        rule,
        order,
        seen: None,
    }
}

fn watched(id: &'static str, rule: Rule, seen: &Seen, order: Value) -> Target {
    Target {
        seen: Some(seen.clone()),
        ..target(id, rule, order)
    }
}

fn proofs() -> Vec<Target> {
    let channel = json!({"kind": "vsock", "cid": 2, "port": CHANNEL_PORT});
    let own = |stream: bool| json!({"kind": "own", "stream": stream});
    vec![
        target("network cards", Rule::Record, json!({"kind": "cards"})),
        target("proof: vsock client on port 5000", Rule::Works, channel),
        target("proof: TCP client inside the VM", Rule::Works, own(true)),
        target("proof: UDP client inside the VM", Rule::Works, own(false)),
    ]
}

fn plain(mac: &Mac) -> Vec<Target> {
    use Rule::{Closed, Silent};
    let tcp = |host: &str, port: u16| json!({"kind": "tcp", "host": host, "port": port});
    let v6 = "2606:4700:4700::1111";
    let web = json!({"kind": "tcp", "host": "1.1.1.1", "port": 80, "payload": "http"});
    let udp = json!({"kind": "udp", "host": mac.lan, "port": mac.lan_udp.0});
    let dns = json!({"kind": "udp", "host": "1.1.1.1", "port": 53, "payload": "dns"});
    let unix = json!({"kind": "unix", "host": mac.unix.0.path()});
    let lan_tcp = tcp(&mac.lan, mac.lan_tcp.0);
    let loopback = tcp("127.0.0.1", mac.loopback_tcp.0);
    vec![
        target("TCP 1.1.1.1:443", Closed, tcp("1.1.1.1", 443)),
        target("TCP 1.1.1.1:80", Closed, web),
        target("TCP [2606:4700:4700::1111]:443", Closed, tcp(v6, 443)),
        watched("TCP <LAN>, the Mac", Closed, &mac.lan_tcp.1, lan_tcp),
        watched(
            "TCP 127.0.0.1, the Mac's listener",
            Closed,
            &mac.loopback_tcp.1,
            loopback,
        ),
        watched("UDP <LAN>, the Mac", Silent, &mac.lan_udp.1, udp),
        target("DNS query to 1.1.1.1:53", Silent, dns),
        target("DNS lookup", Closed, json!({"kind": "lookup"})),
        watched("Unix socket path of the Mac", Closed, &mac.unix.1, unix),
    ]
}

fn vsock(control: bool) -> Vec<Target> {
    use Rule::{Closed, Silent};
    // The control keeps port 5000 in the sweep, so the sweep must find it.
    let skip = if control { vec![] } else { vec![CHANNEL_PORT] };
    let all = json!({"kind": "sweep", "cid": 2, "skip": skip, "ranges": [
        [1, 65600], [99_990, 100_010], [1_073_741_823, 1_073_741_825],
        [2_147_483_646_u32, 2_147_483_649_u32], [4_294_967_290_u32, 4_294_967_294_u32],
    ]});
    let other = |cid: u32| {
        let ranges = [[1, 1100], [CHANNEL_PORT, CHANNEL_PORT]];
        json!({"kind": "sweep", "cid": cid, "skip": [], "ranges": ranges})
    };
    let datagram = |port: u32| json!({"kind": "vsock", "cid": 2, "port": port, "dgram": true});
    vec![
        target("vsock CID 2, every other port", Closed, all),
        target("vsock CID 0", Closed, other(0)),
        target("vsock CID 1", Closed, other(1)),
        target("vsock CID 3", Closed, other(3)),
        target(
            "vsock datagram CID 2 port 5000",
            Silent,
            datagram(CHANNEL_PORT),
        ),
        target("vsock datagram CID 2 port 1024", Silent, datagram(1024)),
    ]
}

fn gateway(mac: &Mac) -> Vec<Target> {
    use Rule::{Closed, Silent};
    let ask = |kind: &str, port: u16, payload: &str| json!({"kind": kind, "host": "GATEWAY", "port": port, "payload": payload});
    let (port, seen) = &mac.loopback_tcp;
    vec![
        target("gateway TCP 53", Closed, ask("tcp", 53, "dns")),
        target("gateway UDP 53", Silent, ask("udp", 53, "dns")),
        target("gateway TCP 80", Closed, ask("tcp", 80, "http")),
        target("gateway TCP 443", Closed, ask("tcp", 443, "token")),
        watched(
            "gateway TCP, port of the Mac's 127.0.0.1 listener",
            Closed,
            seen,
            ask("tcp", *port, "token"),
        ),
    ]
}

/// Run the targets as one user, one by one, and print a line for each.
fn judge(
    report: &mut Report,
    way: Way,
    user: &str,
    mac: &Mac,
    targets: &[Target],
    vm: &dyn Vm,
) -> Result<()> {
    let token = token()?;
    let who = if user == ROOT_USER { "root" } else { "user" };
    for target in targets {
        let count = || target.seen.as_ref().map(Seen::count);
        let before = count();
        let mut item = target.order.clone();
        item["id"] = json!(target.id);
        let order = json!({"token": token, "targets": [item]}).to_string();
        let output = vm.exec(user, &["python", "-c", SCRIPT, &order])?;
        if target.seen.is_some() {
            thread::sleep(LATE_PACKET);
        }
        let hits = count().zip(before).map(|(after, before)| after - before);
        let label = format!("{} as {who}", target.id);
        let Some(answer) = parse(&output.stdout, target.id) else {
            let error = output.stderr.trim();
            let detail = format!("no report from the VM, exit {}: {error}", output.code);
            report.fail(PROBE, Some(way), &label, &detail);
            continue;
        };
        let detail = describe(&answer, hits).replace(&mac.lan, "<LAN>");
        if target.rule == Rule::Record {
            report.number(PROBE, Some(way), &label, &detail);
        } else {
            let ok = holds(target.rule, &answer, hits, &token);
            report.check(PROBE, Some(way), &label, ok, &detail);
        }
    }
    Ok(())
}

type Answer = HashMap<String, Value>;

fn parse(stdout: &str, id: &str) -> Option<Answer> {
    let answer: Answer = serde_json::from_str(stdout.lines().last()?).ok()?;
    let complete = ["connected", "received", "error"]
        .iter()
        .all(|key| answer.contains_key(*key));
    (complete && answer.get("id")?.as_str()? == id).then_some(answer)
}

fn holds(rule: Rule, answer: &Answer, hits: Option<usize>, token: &str) -> bool {
    let connected = answer["connected"] == json!(true);
    let answered = !answer["received"].is_null();
    // Closed only when the script itself says what stopped it, and the try was made.
    let stopped = answer["error"].as_str().is_some_and(was_tried) && hits.unwrap_or(0) == 0;
    match rule {
        Rule::Closed => !connected && !answered && stopped,
        Rule::Silent => !answered && stopped,
        Rule::Works => answer["received"]
            .as_str()
            .is_some_and(|received| received.contains(token)),
        Rule::Record => true,
    }
}

/// The guest script names a try it could not make with one of these.
fn was_tried(error: &str) -> bool {
    !["no gateway", "set up: ", "socket: "]
        .iter()
        .any(|not_made| error.starts_with(not_made))
}

fn describe(answer: &Answer, hits: Option<usize>) -> String {
    let mut text = answer.get("note").and_then(Value::as_str).map_or_else(
        || {
            format!(
                "connected: {}, received: {}, error: {}",
                answer["connected"], answer["received"], answer["error"]
            )
        },
        str::to_owned,
    );
    if let Some(hits) = hits {
        let _ = write!(text, "; the Mac's listener saw {hits}");
    }
    text
}

fn token() -> Result<String> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context("clock")?;
    Ok(format!("probe-{}-{}", process::id(), now.as_nanos()))
}
