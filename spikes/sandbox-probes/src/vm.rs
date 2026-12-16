//! The VM interface of D3: a probe does not know which way serves it.

use std::os::unix::net::UnixListener;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;
use std::{fs, process};

use anyhow::{Context, Result, ensure};

use crate::home::{self, Home};
use crate::process::Output;
use crate::program::Program;

pub const IMAGE: &str = "docker.io/library/python@sha256:03d49e06b761277805c529646a538515c22d7b1e2240fc62b704b0e027a2ae2e";
pub const USER: &str = "1000:1000";
pub const ROOT_USER: &str = "0:0";
pub const CPUS: u8 = 1;
pub const MEMORY_MIB: u32 = 512;
pub const CHANNEL_PORT: u32 = 5000;
/// macOS refuses a longer socket path.
pub const MAX_SOCKET_PATH: usize = 104;
/// A command in a VM that takes longer than this has hung.
pub const EXEC_LIMIT: Duration = Duration::from_secs(300);
const DEFAULT_LIFETIME: Duration = Duration::from_secs(600);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Library,
    Program,
}

impl Way {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Library => "library",
            Self::Program => "program",
        }
    }
}

/// A folder of the Mac inside the VM.
#[derive(Clone, Debug)]
pub struct Mount {
    pub host: PathBuf,
    pub guest: String,
    pub read_only: bool,
}

/// How to build a VM; [`VmSpec::product`] is the VM of D2.
#[derive(Clone, Debug)]
pub struct VmSpec {
    pub name: String,
    /// The Unix socket on the Mac behind vsock port [`CHANNEL_PORT`].
    pub socket: PathBuf,
    /// Only a control run switches the network on.
    pub network: bool,
    pub mounts: Vec<Mount>,
    pub max_duration: Duration,
    /// An attached VM ends with the process that started it.
    pub detached: bool,
    /// Program way, attached: `msb run` runs `cat` on a pipe this program
    /// holds, so the command ends when this program does.
    pub ends_with_stdin: bool,
}

impl VmSpec {
    pub fn product(way: Way, socket: &Path) -> Self {
        Self {
            name: next_name(),
            socket: socket.to_owned(),
            network: false,
            mounts: Vec::new(),
            max_duration: DEFAULT_LIFETIME,
            // D3: `create()` of the library is attached, `msb create` is detached.
            detached: way == Way::Program,
            ends_with_stdin: false,
        }
    }
}

pub trait Vm: Send + Sync {
    /// Run a command as `user` (`uid:gid`) and wait for it.
    fn exec(&self, user: &str, argv: &[&str]) -> Result<Output>;
    /// The `msb` process that holds the VM; `None` when it is gone.
    fn pid(&self) -> Result<Option<u32>>;
    /// Stop the VM and remove its saved state.
    fn destroy(self: Box<Self>) -> Result<()>;
}

/// Starts VMs in one `MSB_HOME`.
pub trait Starter: Send + Sync {
    fn start(&self, spec: &VmSpec) -> Result<Box<dyn Vm>>;
}

pub fn open(way: Way, home: &Home) -> Result<Box<dyn Starter>> {
    match way {
        Way::Program => Ok(Box::new(Program::new(home.clone()))),
        Way::Library => open_library(home),
    }
}

#[cfg(feature = "library")]
fn open_library(home: &Home) -> Result<Box<dyn Starter>> {
    Ok(Box::new(crate::library::Library::new(home)?))
}

#[cfg(not(feature = "library"))]
fn open_library(_home: &Home) -> Result<Box<dyn Starter>> {
    anyhow::bail!("built without the `library` feature; use --way program")
}

/// The Mac's end of the channel, removed when dropped.
pub struct HostSocket {
    path: PathBuf,
    pub listener: UnixListener,
}

impl HostSocket {
    pub fn bind() -> Result<Self> {
        Self::bind_in(&Self::folder()?)
    }

    /// The folder of every probe's sockets but `sleep-watch`'s.
    pub fn folder() -> Result<PathBuf> {
        Ok(home::root()?.join("s"))
    }

    pub fn bind_in(folder: &Path) -> Result<Self> {
        fs::create_dir_all(folder)?;
        let path = folder.join(next_name());
        let length = path.as_os_str().len();
        ensure!(length < MAX_SOCKET_PATH, "socket path has {length} bytes");
        let listener = UnixListener::bind(&path).context("listen on the channel socket")?;
        Ok(Self { path, listener })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for HostSocket {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

/// Unique across runs: the process id and a counter.
fn next_name() -> String {
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    let number = COUNTER.fetch_add(1, Ordering::Relaxed);
    format!("p{}-{number}", process::id())
}
