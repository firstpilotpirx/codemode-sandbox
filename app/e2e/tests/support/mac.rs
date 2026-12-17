//! The Mac of the scenarios: one folder for the whole run, prepared once, and its processes.
//!
//! `scripts/run-e2e.sh` makes the folder, names it in `E2E_HOME` and removes it. The processes of
//! this run are those whose command holds the folder's path.

use std::env;
use std::fs::{self, File};
use std::io::Read;
use std::path::PathBuf;
use std::process::Output;
use std::time::Duration;

use anyhow::{Context, ensure};
use tokio::process::Command;
use tokio::sync::OnceCell;
use tokio::time::{sleep, timeout};

const PATIENCE: Duration = Duration::from_secs(20);
const A_MOMENT: Duration = Duration::from_millis(50);
const KEY_BYTES: usize = 16;

static PREPARATION: OnceCell<Output> = OnceCell::const_new();

pub(crate) fn program() -> anyhow::Result<String> {
    env::var("SUT_BIN").context("SUT_BIN must hold the program's path")
}

fn root() -> anyhow::Result<PathBuf> {
    let root = env::var("E2E_HOME").context("E2E_HOME must hold the folder of this run")?;
    Ok(PathBuf::from(root))
}

/// The program's folder that the scenarios share.
pub(crate) fn shared_home() -> anyhow::Result<PathBuf> {
    Ok(root()?.join("h"))
}

/// A program's folder that nobody prepares.
pub(crate) fn bare_home() -> anyhow::Result<PathBuf> {
    Ok(root()?.join("b"))
}

/// The test source, under a path of this run.
pub(crate) fn test_source() -> anyhow::Result<PathBuf> {
    Ok(root()?.join("test_source"))
}

/// Runs `setup` on the shared folder at the first need and gives what that one run left. It proves
/// first that nothing was there.
pub(crate) async fn preparation() -> anyhow::Result<&'static Output> {
    PREPARATION.get_or_try_init(prepare).await
}

/// Whether `setup` already ran in this run.
pub(crate) fn is_prepared() -> bool {
    PREPARATION.initialized()
}

async fn prepare() -> anyhow::Result<Output> {
    let home = shared_home()?;
    ensure!(!home.exists(), "{} is not new", home.display());
    let setup = Command::new(program()?)
        .arg("setup")
        .env("CODEMODE_SANDBOX_HOME", home)
        .output()
        .await?;
    Ok(setup)
}

/// A key nobody used before.
pub(crate) fn new_key() -> anyhow::Result<String> {
    let mut bytes = [0; KEY_BYTES];
    File::open("/dev/urandom")?.read_exact(&mut bytes)?;
    Ok(format!("test-key-{:032x}", u128::from_be_bytes(bytes)))
}

/// The processes of this run's VMs.
pub(crate) async fn vms() -> anyhow::Result<Vec<String>> {
    commands_with("/bin/msb").await
}

/// The processes of this run's sources.
pub(crate) async fn sources() -> anyhow::Result<Vec<String>> {
    commands_with("/test_source").await
}

/// The socket of the VM in this slot.
pub(crate) fn socket(slot: u32) -> anyhow::Result<PathBuf> {
    Ok(shared_home()?.join(format!("run/{slot}/s")))
}

/// What VMs leave on the disk: their saved state and their sockets.
pub(crate) fn saved_sandboxes() -> anyhow::Result<Vec<PathBuf>> {
    let home = shared_home()?;
    let mut left = Vec::new();
    for slot in fs::read_dir(home.join("run"))? {
        let name = slot?.file_name();
        left.push(home.join("run").join(&name).join("s"));
        let vm = format!("cms-{}", name.to_string_lossy());
        left.push(home.join("runtime/0.8.5/sandboxes").join(vm));
    }
    left.retain(|path| path.exists());
    Ok(left)
}

async fn commands_with(program: &str) -> anyhow::Result<Vec<String>> {
    let root = root()?.display().to_string();
    let listing = Command::new("/bin/ps")
        .args(["-axww", "-o", "command="])
        .output()
        .await?;
    let commands = String::from_utf8_lossy(&listing.stdout);
    Ok(commands
        .lines()
        .filter(|command| command.contains(&root) && command.contains(program))
        .map(str::to_owned)
        .collect())
}

/// Whether a process exists; one that only waits to be collected does not count.
pub(crate) async fn is_alive(process: u64) -> anyhow::Result<bool> {
    let state = Command::new("/bin/ps")
        .args(["-o", "state=", "-p", &process.to_string()])
        .output()
        .await?;
    let state = String::from_utf8_lossy(&state.stdout);
    Ok(!state.trim().is_empty() && !state.starts_with('Z'))
}

/// Waits until this run has `count` VMs.
pub(crate) async fn wait_for_vms(count: usize) -> anyhow::Result<()> {
    let seen = async {
        while vms().await?.len() != count {
            sleep(A_MOMENT).await;
        }
        anyhow::Ok(())
    };
    timeout(PATIENCE, seen)
        .await
        .with_context(|| format!("{count} VMs never ran"))?
}

/// Waits until the script in this slot has its channel, which opens just before it runs.
pub(crate) async fn wait_for_channel(slot: u32) -> anyhow::Result<()> {
    let socket = socket(slot)?;
    let seen = async {
        while !socket.exists() {
            sleep(A_MOMENT).await;
        }
    };
    timeout(PATIENCE, seen)
        .await
        .with_context(|| format!("no script runs in slot {slot}"))
}

/// Waits until a source runs: a source starts at the first call of a script.
pub(crate) async fn wait_for_a_call() -> anyhow::Result<()> {
    let seen = async {
        while sources().await?.is_empty() {
            sleep(A_MOMENT).await;
        }
        anyhow::Ok(())
    };
    timeout(PATIENCE, seen).await.context("no source started")?
}
