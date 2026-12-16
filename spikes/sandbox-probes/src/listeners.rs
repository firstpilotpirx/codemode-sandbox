//! Listeners on the Mac that a closed VM must never reach.

use std::io::{self, Read, Write};
use std::net::{IpAddr, SocketAddr, TcpListener, UdpSocket};
use std::os::unix::net::UnixListener;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;
use std::time::Duration;

use anyhow::Result;

const READ_LIMIT: Duration = Duration::from_secs(2);
const MESSAGE: usize = 512;

/// Counts everything that arrives and echoes it; the threads live until the
/// program ends.
#[derive(Clone, Default)]
pub struct Seen(Arc<AtomicUsize>);

impl Seen {
    fn add(&self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }

    pub fn count(&self) -> usize {
        self.0.load(Ordering::SeqCst)
    }
}

/// The address the Mac would use towards the internet. Sends no packet.
pub fn lan_address() -> Result<IpAddr> {
    let socket = UdpSocket::bind("0.0.0.0:0")?;
    socket.connect("1.1.1.1:53")?;
    Ok(socket.local_addr()?.ip())
}

pub fn tcp(address: IpAddr) -> Result<(u16, Seen)> {
    let listener = TcpListener::bind(SocketAddr::new(address, 0))?;
    let port = listener.local_addr()?.port();
    let seen = Seen::default();
    let counter = seen.clone();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            counter.add();
            let _ = stream.set_read_timeout(Some(READ_LIMIT));
            thread::spawn(move || echo(stream));
        }
    });
    Ok((port, seen))
}

pub fn udp(address: IpAddr) -> Result<(u16, Seen)> {
    let socket = UdpSocket::bind(SocketAddr::new(address, 0))?;
    let port = socket.local_addr()?.port();
    let seen = Seen::default();
    let counter = seen.clone();
    thread::spawn(move || {
        let mut buffer = [0; MESSAGE];
        while let Ok((length, sender)) = socket.recv_from(&mut buffer) {
            counter.add();
            let _ = socket.send_to(&buffer[..length], sender);
        }
    });
    Ok((port, seen))
}

pub fn unix(listener: &UnixListener) -> Result<Seen> {
    let listener = listener.try_clone()?;
    let seen = Seen::default();
    let counter = seen.clone();
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            counter.add();
            let _ = stream.set_read_timeout(Some(READ_LIMIT));
            thread::spawn(move || echo(stream));
        }
    });
    Ok(seen)
}

fn echo(mut stream: impl Read + Write) -> io::Result<()> {
    let mut buffer = [0; MESSAGE];
    let length = stream.read(&mut buffer)?;
    stream.write_all(&buffer[..length])
}
