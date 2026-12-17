use anyhow::{Context, ensure};
use cucumber::{given, then, when};
use serde_json::{Value, json};

use crate::E2eWorld;
use crate::support::{Agent, mac};

const ASK_FOR_PROCESSES: &str = "\
import json
print(json.dumps(sdk.github.processes()))
";

#[given("a connected source")]
async fn connected_source(world: &mut E2eWorld) -> anyhow::Result<()> {
    world.connect("").await?;
    let answer = world.agent()?.run(ASK_FOR_PROCESSES).await?;
    ensure!(!answer.is_failure, "{answer:?}");
    let processes: Value = serde_json::from_str(&answer.texts.concat())?;
    for name in ["own", "child"] {
        let process = processes[name].as_u64().context("no process")?;
        ensure!(mac::is_alive(process).await?, "{name} does not run");
        world.processes.push(process);
    }
    Ok(())
}

#[given("no settings file")]
async fn no_settings(world: &mut E2eWorld) -> anyhow::Result<()> {
    let home = mac::bare_home()?;
    ensure!(!home.join("settings.toml").exists(), "there are settings");
    world.agent = Some(Agent::connect(&home, "").await?);
    Ok(())
}

#[when("the agent disconnects")]
async fn disconnect(world: &mut E2eWorld) -> anyhow::Result<()> {
    let agent = world.agent()?;
    agent.disconnect();
    let status = agent.ended().await?;
    ensure!(status.success(), "{status}");
    Ok(())
}

#[when("the agent searches for a function")]
async fn search(world: &mut E2eWorld) -> anyhow::Result<()> {
    let words = json!({ "query": "issue" });
    let answer = world.agent()?.ask("search_functions", words).await?;
    world.answers.push(answer);
    Ok(())
}

#[then("the process of the source is gone")]
async fn source_is_gone(world: &mut E2eWorld) -> anyhow::Result<()> {
    ensure!(!world.processes.is_empty(), "no process is known");
    for process in &world.processes {
        ensure!(!mac::is_alive(*process).await?, "{process} still runs");
    }
    Ok(())
}

#[then("the answer says that no source is connected and how to add one")]
fn says_how_to_add(world: &mut E2eWorld) -> anyhow::Result<()> {
    let text = world.success()?.concat();
    let settings = mac::bare_home()?.join("settings.toml");
    let start = format!(
        concat!(
            "No source is connected. To add one, ask the user to write it into {}, ",
            "for example:\n\n[[sources]]\n"
        ),
        settings.display()
    );
    ensure!(text.starts_with(&start), "{text}");
    Ok(())
}
