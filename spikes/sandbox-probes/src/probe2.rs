//! Probe 2: the one channel to the Mac carries many calls at once and loses
//! nothing, also when the Mac closes right after its last byte.

use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Write};
use std::os::unix::net::{UnixListener, UnixStream};
use std::sync::{Arc, Barrier, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};

use crate::home::Home;
use crate::report::Report;
use crate::runtime::hex;
use crate::stats;
use crate::vm::{self, HostSocket, MAX_SOCKET_PATH, USER, Vm, VmSpec, Way};

const PROBE: &str = "probe2";
const SCRIPT: &str = include_str!("guest/channel.py");
const MIB: usize = 1024 * 1024;
const CHUNK: usize = 64 * 1024;
const COUNTER: usize = 8;
const LIMIT: Duration = Duration::from_secs(120);

/// `connections` at once, each `up` bytes to the Mac and `down` bytes back.
#[derive(Clone, Copy)]
struct Load {
    target: &'static str,
    connections: usize,
    up: usize,
    down: usize,
    rounds: usize,
}

const LOADS: [Load; 2] = [
    Load {
        target: "64 connections at once, 5 MiB each way",
        connections: 64,
        up: 5 * MIB,
        down: 5 * MIB,
        rounds: 3,
    },
    Load {
        target: "one answer of 16 MiB",
        connections: 1,
        up: 1024,
        down: 16 * MIB,
        rounds: 10,
    },
];

/// What the Mac's end of one connection saw.
struct HostSide {
    index: u64,
    received: String,
    sent: String,
    up_seconds: f64,
}

#[derive(Deserialize)]
struct GuestReport {
    results: Vec<GuestSide>,
    down_seconds: Option<f64>,
}

#[derive(Deserialize)]
struct GuestSide {
    index: u64,
    error: Option<String>,
    sent: Option<String>,
    received: Option<String>,
    length: Option<usize>,
}

#[derive(Default)]
struct Speeds {
    up: Vec<f64>,
    down: Vec<f64>,
}

pub fn run(report: &mut Report, ways: &[Way], control: bool) -> Result<()> {
    let home = Home::main()?;
    for &way in ways {
        let socket = HostSocket::bind()?;
        let length = socket.path().as_os_str().len();
        report.check(
            PROBE,
            Some(way),
            "socket path under 104 bytes",
            length < MAX_SOCKET_PATH,
            &format!("{length} bytes"),
        );
        let vm = vm::open(way, &home)?.start(&VmSpec::product(way, socket.path()))?;
        for load in LOADS {
            measure(report, way, &*vm, &socket.listener, load, control);
        }
        vm.destroy()?;
    }
    Ok(())
}

fn measure(
    report: &mut Report,
    way: Way,
    vm: &dyn Vm,
    listener: &UnixListener,
    load: Load,
    control: bool,
) {
    let mut speeds = Speeds::default();
    for round in 1..=load.rounds {
        if let Err(error) = transfer(vm, listener, load, control, &mut speeds) {
            let detail = format!("round {round} of {}: {error:#}", load.rounds);
            report.fail(PROBE, Some(way), load.target, &detail);
            return;
        }
    }
    let detail = format!("{} rounds, every length and hash equal", load.rounds);
    report.pass(PROBE, Some(way), load.target, &detail);
    // 1 KiB to the Mac says nothing about speed.
    if load.up >= MIB {
        let target = format!("{}: VM to Mac", load.target);
        report.number(PROBE, Some(way), &target, &spread(&mut speeds.up));
    }
    let target = format!("{}: Mac to VM", load.target);
    report.number(PROBE, Some(way), &target, &spread(&mut speeds.down));
}

fn transfer(
    vm: &dyn Vm,
    listener: &UnixListener,
    load: Load,
    control: bool,
    speeds: &mut Speeds,
) -> Result<()> {
    let host = serve(listener.try_clone()?, load, control);
    let order = json!({"connections": load.connections, "up": load.up, "down": load.down});
    let output = vm.exec(USER, &["python", "-c", SCRIPT, &order.to_string()])?;
    ensure!(output.code == 0, "the VM's script: {}", output.stderr);
    let guest: GuestReport = serde_json::from_str(output.stdout.trim())?;
    for side in &guest.results {
        if let Some(error) = &side.error {
            anyhow::bail!("connection {}: {error}", side.index);
        }
    }
    let host: Vec<HostSide> = host
        .recv_timeout(LIMIT)
        .context("the Mac's end did not finish")?
        .into_iter()
        .collect::<Result<_>>()?;
    compare(load, &guest.results, &host)?;

    let up_seconds = host.iter().map(|side| side.up_seconds).fold(0.0, f64::max);
    let down_seconds = guest.down_seconds.context("no read time")?;
    speeds
        .up
        .push(mib(load.up * load.connections)? / up_seconds);
    speeds
        .down
        .push(mib(load.down * load.connections)? / down_seconds);
    Ok(())
}

fn compare(load: Load, guest: &[GuestSide], host: &[HostSide]) -> Result<()> {
    ensure!(guest.len() == load.connections, "{} answers", guest.len());
    let host: HashMap<u64, &HostSide> = host.iter().map(|side| (side.index, side)).collect();
    let mut wrong = Vec::new();
    for side in guest {
        let mac = host.get(&side.index).context("unknown connection")?;
        if side.length != Some(load.down) {
            let length = side.length.unwrap_or(0);
            wrong.push(format!("connection {}: {length} bytes came", side.index));
        }
        if side.sent.as_ref() != Some(&mac.received) {
            wrong.push(format!("connection {}: VM to Mac hash differs", side.index));
        }
        if side.received.as_ref() != Some(&mac.sent) {
            wrong.push(format!("connection {}: Mac to VM hash differs", side.index));
        }
    }
    ensure!(wrong.is_empty(), "{}", wrong.join("; "));
    Ok(())
}

/// Accept the round's connections. The barrier holds all of them open before
/// the first byte moves.
fn serve(
    listener: UnixListener,
    load: Load,
    control: bool,
) -> mpsc::Receiver<Vec<Result<HostSide>>> {
    let (done, finished) = mpsc::channel();
    thread::spawn(move || {
        let barrier = Arc::new(Barrier::new(load.connections));
        let sides = Arc::new(Mutex::new(Vec::new()));
        let mut threads = Vec::new();
        for stream in listener.incoming().take(load.connections).flatten() {
            let (barrier, sides) = (Arc::clone(&barrier), Arc::clone(&sides));
            threads.push(thread::spawn(move || {
                let side = one_connection(stream, &barrier, control);
                if let Ok(mut sides) = sides.lock() {
                    sides.push(side);
                }
            }));
        }
        for thread in threads {
            let _ = thread.join();
        }
        let sides = sides
            .lock()
            .map(|mut sides| std::mem::take(&mut *sides))
            .unwrap_or_default();
        let _ = done.send(sides);
    });
    finished
}

fn one_connection(mut stream: UnixStream, barrier: &Barrier, control: bool) -> Result<HostSide> {
    stream.set_read_timeout(Some(LIMIT))?;
    stream.set_write_timeout(Some(LIMIT))?;
    let index = number(&mut stream)?;
    let up = usize::try_from(number(&mut stream)?)?;
    let down = usize::try_from(number(&mut stream)?)?;
    barrier.wait();
    let started = Instant::now();
    let received = receive(&mut stream, up)?;
    let up_seconds = started.elapsed().as_secs_f64();
    // The control changes one byte on the wire of one connection.
    let sent = send(&mut stream, down, control && index == 0)?;
    // Closed here, right after the last byte.
    drop(stream);
    Ok(HostSide {
        index,
        received,
        sent,
        up_seconds,
    })
}

fn number(stream: &mut UnixStream) -> Result<u64> {
    let mut bytes = [0; COUNTER];
    stream.read_exact(&mut bytes)?;
    Ok(u64::from_be_bytes(bytes))
}

fn receive(stream: &mut UnixStream, length: usize) -> Result<String> {
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; CHUNK];
    let mut left = length;
    while left > 0 {
        let wanted = left.min(CHUNK);
        let read = stream.read(&mut buffer[..wanted])?;
        ensure!(read > 0, "the VM closed {left} bytes early");
        hasher.update(&buffer[..read]);
        left -= read;
    }
    Ok(hex(&hasher.finalize()))
}

/// Send `length` bytes, each chunk with its number; returns their hash.
fn send(stream: &mut UnixStream, length: usize, change_one_byte: bool) -> Result<String> {
    let mut chunk = vec![0; CHUNK];
    File::open("/dev/urandom")?.read_exact(&mut chunk)?;
    let mut hasher = Sha256::new();
    let mut left = length;
    let mut count: u64 = 0;
    while left > 0 {
        chunk[..COUNTER].copy_from_slice(&count.to_be_bytes());
        let size = left.min(CHUNK);
        hasher.update(&chunk[..size]);
        if change_one_byte && left == size {
            chunk[size - 1] ^= 1;
        }
        stream.write_all(&chunk[..size])?;
        left -= size;
        count += 1;
    }
    Ok(hex(&hasher.finalize()))
}

fn mib(bytes: usize) -> Result<f64> {
    Ok(f64::from(u32::try_from(bytes)?) / f64::from(u32::try_from(MIB)?))
}

/// Median, smallest and largest MiB per second.
fn spread(values: &mut [f64]) -> String {
    values.sort_by(f64::total_cmp);
    let [smallest, .., largest] = values else {
        return "too few rounds".to_owned();
    };
    let (smallest, largest) = (*smallest, *largest);
    let median = stats::median(values);
    format!(
        "{median:.0} MiB/s median of {}, {smallest:.0} to {largest:.0}, hashing included",
        values.len()
    )
}
