use std::sync::Arc;

use anyhow::{Context, ensure};
use cucumber::{given, then, when};
use tokio::sync::Barrier;

use super::ScriptsWorld;
use crate::support::{FakeHost, FakeScript, locked};

const NAMES: [&str; 2] = ["first", "second"];

fn slots(host: &FakeHost) -> Vec<u32> {
    locked(&host.mac.sandboxes).keys().copied().collect()
}

#[given("a script is running")]
async fn running_script(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    world.start("").await?;
    world.set_script(FakeScript {
        prints: "went on\n".to_owned(),
        never_ends: true,
        ..FakeScript::default()
    });
    world.begin_script("pass").await
}

#[given("two scripts that each take some seconds")]
async fn two_scripts(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    world.start("").await?;
    world.set_script(FakeScript {
        meets: Some(Arc::new(Barrier::new(NAMES.len()))),
        ..FakeScript::default()
    });
    Ok(())
}

#[given(
    "an earlier program was killed and left a sandbox, and another program is running a script"
)]
async fn killed_and_other(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    running_script(world).await?;
    let mac = &world.host.mac;
    let left = mac.add();
    if let Some(sandbox) = locked(&mac.sandboxes).get_mut(&left) {
        sandbox.is_abandoned = true;
    }
    ensure!(slots(&world.host) == [1, 2], "{:?}", slots(&world.host));
    Ok(())
}

#[when("its sandbox stops unexpectedly")]
async fn sandbox_stops(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    for sandbox in locked(&world.host.mac.sandboxes).values() {
        sandbox.lost.cancel();
    }
    world.wait_for_scripts().await
}

#[when("the agent runs both at once")]
async fn run_both(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    for name in NAMES {
        world.begin_script(name).await?;
    }
    world.wait_for_scripts().await
}

#[when("a new program starts")]
async fn new_program(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    let mut host = FakeHost::that_is_ready();
    host.mac = world.host.mac.clone();
    let other = std::mem::replace(&mut world.host, Arc::new(host));
    world.other_host = Some(other);
    world.connect("").await
}

#[then("the agent gets a failure that says the sandbox was lost, not the script's fault")]
fn sandbox_was_lost(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    let text = &world.failure()?[0];
    let expected = "The sandbox was lost while the script ran. \
                    This is not a mistake in the script; run it again.";
    ensure!(text.starts_with(expected), "{text}");
    Ok(())
}

#[then("the next script runs normally")]
async fn next_script_runs(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    world.set_script(FakeScript::default());
    world.run_script().await?;
    world.success()?;
    ensure!(slots(&world.host).is_empty(), "a sandbox is left");
    Ok(())
}

#[then("both end with their own result")]
fn own_results(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    ensure!(world.answers.len() == NAMES.len(), "{:?}", world.answers);
    for (answer, name) in world.answers.iter().zip(NAMES) {
        ensure!(!answer.is_failure, "{answer:?}");
        ensure!(answer.texts.concat().contains(name), "{answer:?}");
    }
    Ok(())
}

#[then("neither sees the other's files")]
fn own_files(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    for (answer, name) in world.answers.iter().zip(NAMES) {
        ensure!(answer.texts == [name], "{answer:?}");
    }
    Ok(())
}

#[then("the left sandbox is removed")]
fn left_is_removed(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    let slots = slots(&world.host);
    ensure!(slots == [1], "{slots:?}");
    Ok(())
}

#[then("the script of the other program goes on")]
async fn other_goes_on(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    let other = world.other_host.as_ref().context("no other program")?;
    other.finished.cancel();
    world.wait_for_scripts().await?;
    let texts = world.success()?;
    ensure!(texts == ["went on\n"], "{texts:?}");
    Ok(())
}
