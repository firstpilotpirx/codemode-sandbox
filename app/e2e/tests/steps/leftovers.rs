use anyhow::{Context, ensure};
use cucumber::{given, then, when};
use serde_json::json;

use crate::E2eWorld;
use crate::support::{Agent, mac};

/// Calls the source first, so that a running source shows that the script runs.
const ENDLESS_AFTER_A_CALL: &str = "\
sdk.github.echo(text='it runs')
while True: pass
";
/// Long enough for another program to be killed and a third one to start.
const LONG_SCRIPT: &str = "\
import time
time.sleep(10)
print('went on')
";
const LEFT_SLOT: u32 = 1;
const OTHER_SLOT: u32 = 2;

#[given("a script is running")]
async fn running_script(world: &mut E2eWorld) -> anyhow::Result<()> {
    world.connect("").await?;
    world.agent()?.begin(ENDLESS_AFTER_A_CALL).await?;
    mac::wait_for_a_call().await?;
    // WHY: proves that the later looks for a left VM would see one.
    let (vms, saved) = (mac::vms().await?, mac::saved_sandboxes()?);
    ensure!(
        vms.len() == 1 && saved.len() == 2,
        "a VM, its state and its socket: {vms:?} {saved:?}"
    );
    Ok(())
}

#[given(
    "an earlier program was killed and left a sandbox, and another program is running a script"
)]
async fn killed_and_other(world: &mut E2eWorld) -> anyhow::Result<()> {
    running_script(world).await?;
    let mut killed = world.agent.take().context("no agent is connected")?;

    let mut other = Agent::connect(&mac::shared_home()?, "").await?;
    world.running.push(other.begin(LONG_SCRIPT).await?);
    world.others.push(other);
    mac::wait_for_channel(OTHER_SLOT).await?;

    killed.kill().await?;
    ensure!(mac::socket(LEFT_SLOT)?.exists(), "nothing was left");
    Ok(())
}

#[when("the agent closes the connection")]
fn close_connection(world: &mut E2eWorld) -> anyhow::Result<()> {
    world.agent()?.disconnect();
    Ok(())
}

#[when("a new program starts")]
async fn new_program(world: &mut E2eWorld) -> anyhow::Result<()> {
    let mut agent = Agent::connect(&mac::shared_home()?, "").await?;
    agent
        .ask("search_functions", json!({ "query": "issue" }))
        .await?;
    world.agent = Some(agent);
    Ok(())
}

#[then("the program ends")]
async fn program_ends(world: &mut E2eWorld) -> anyhow::Result<()> {
    let status = world.agent()?.ended().await?;
    ensure!(status.success(), "{status}");
    Ok(())
}

#[then("the left sandbox is removed")]
async fn left_is_removed(_world: &mut E2eWorld) -> anyhow::Result<()> {
    mac::wait_for_vms(1).await?;
    let left = mac::saved_sandboxes()?;
    let name = format!("cms-{LEFT_SLOT}");
    ensure!(!mac::socket(LEFT_SLOT)?.exists(), "{left:?}");
    ensure!(!left.iter().any(|path| path.ends_with(&name)), "{left:?}");
    Ok(())
}

#[then("the script of the other program goes on")]
async fn other_goes_on(world: &mut E2eWorld) -> anyhow::Result<()> {
    let script = world.running.pop().context("no script runs")?;
    let other = world.others.first_mut().context("no other program")?;
    let answer = other.answer(script).await?;
    ensure!(
        !answer.is_failure && answer.texts == ["went on\n"],
        "{answer:?}"
    );
    Ok(())
}
