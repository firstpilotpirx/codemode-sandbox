//! The slots of the sandboxes and what a killed program leaves in them.

use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

use crate::vm::{PreparedMac, script, spec};
use anyhow::{Context, Result};
use microsandbox::{Context as _, LocalContext};
use scripts::SandboxService;

/// Another program with one sandbox, which it names by its slot.
struct Holder {
    process: Child,
    slot: u32,
}

impl Holder {
    fn start(mac: &PreparedMac) -> Result<Self> {
        let mut process = Command::new(holder_program()?)
            .arg(mac.folder.root())
            .stdout(Stdio::piped())
            .spawn()?;
        let output = process.stdout.take().context("no output")?;
        let mut line = String::new();
        BufReader::new(output).read_line(&mut line)?;
        let slot = line.trim().parse()?;
        Ok(Self { process, slot })
    }

    fn kill(&mut self) -> Result<()> {
        self.process.kill()?;
        self.process.wait()?;
        Ok(())
    }
}

impl Drop for Holder {
    fn drop(&mut self) {
        let _ = self.kill();
    }
}

/// The example `sandbox_holder`, which cargo builds beside the tests.
fn holder_program() -> Result<PathBuf> {
    let test = std::env::current_exe()?;
    let profile = test.ancestors().nth(2).context("no target folder")?;
    Ok(profile.join("examples/sandbox_holder"))
}

#[tokio::test]
async fn a_sandbox_takes_the_lowest_free_slot() {
    let mac = PreparedMac::take().await.unwrap();
    let first = mac.create().await.unwrap();
    let second = mac.create().await.unwrap();
    mac.sandboxes.destroy(&first).await;

    let third = mac.create().await.unwrap();
    mac.sandboxes.destroy(&second).await;
    mac.sandboxes.destroy(&third).await;

    assert_eq!((first.slot, second.slot, third.slot), (1, 2, 1));
    assert_eq!(
        first.socket_path,
        mac.folder.socket(1).display().to_string()
    );
}

#[tokio::test]
async fn what_a_killed_program_left_goes_and_the_sandbox_of_a_live_one_stays() {
    let mac = PreparedMac::take().await.unwrap();
    let live = mac.create().await.unwrap();
    let mut killed = Holder::start(&mac).unwrap();
    let left_socket = mac.folder.socket(killed.slot);
    killed.kill().unwrap();
    let was_left = left_socket.exists();

    mac.another_program()
        .unwrap()
        .remove_left_over()
        .await
        .unwrap();

    let after = mac.sandboxes.run(&live, &script("print('on')")).await;
    mac.sandboxes.destroy(&live).await;
    let home = mac.folder.runtime();
    let library = LocalContext::builder()
        .config_path(home.join("config.json"))
        .home(home)
        .build()
        .unwrap()
        .sandboxes();
    let left_vm = library.get(&format!("cms-{}", killed.slot)).await;
    assert_eq!((live.slot, killed.slot), (1, 2));
    assert!(was_left);
    assert!(!left_socket.exists());
    assert!(left_vm.is_err());
    assert_eq!(after.unwrap().printed.text(), "on\n");
}

#[tokio::test]
async fn the_slot_of_a_killed_program_is_used_again() {
    let mac = PreparedMac::take().await.unwrap();
    let mut killed = Holder::start(&mac).unwrap();
    killed.kill().unwrap();

    let next = mac.create().await.unwrap();
    let result = mac.sandboxes.run(&next, &script("print('on')")).await;
    mac.sandboxes.destroy(&next).await;

    assert_eq!(next.slot, killed.slot);
    assert_eq!(result.unwrap().printed.text(), "on\n");
}

#[tokio::test]
async fn the_sandbox_of_another_live_program_keeps_its_slot() {
    let mac = PreparedMac::take().await.unwrap();
    let holder = Holder::start(&mac).unwrap();

    mac.sandboxes.remove_left_over().await.unwrap();
    let next = mac.sandboxes.create(spec()).await.unwrap();
    mac.sandboxes.destroy(&next).await;

    assert_eq!((holder.slot, next.slot), (1, 2));
    assert!(mac.folder.socket(holder.slot).exists());
}
