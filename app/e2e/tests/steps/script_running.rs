use std::fs;
use std::time::Duration;

use anyhow::{Context, ensure};
use cucumber::{given, then, when};
use tokio::time::Instant;

use crate::E2eWorld;
use crate::support::{Agent, mac};

const COUNT_OPEN_ISSUES: &str = "\
count = 0
for page in range(1, 4):
    answer = sdk.github.list_issues(page=page, per_page=10)
    count += sum(issue['state'] == 'open' for issue in answer['issues'])
print(count)
";
const THIRD_LINE_FAILS: &str = "\
issues = {'total': 1}
print('reading page 1')
print(pages['total'])
";
const ENDLESS: &str = "while True: pass";
const LIMIT_IS_TOLD_WITHIN: Duration = Duration::from_secs(5);

#[given("a Mac without the files the program needs")]
fn new_mac(_world: &mut E2eWorld) -> anyhow::Result<()> {
    // WHY: `setup` runs once per run, and the first scenario that needs it starts it. It proves
    // itself that its folder was new.
    ensure!(
        mac::is_prepared() || !mac::shared_home()?.exists(),
        "something is there"
    );
    Ok(())
}

#[given("a Mac that was never prepared")]
async fn unprepared_mac(world: &mut E2eWorld) -> anyhow::Result<()> {
    let home = mac::bare_home()?;
    ensure!(!home.exists(), "{} is not new", home.display());
    world.agent = Some(Agent::connect(&home, "").await?);
    Ok(())
}

#[given("the GitHub source is connected")]
async fn connected_source(world: &mut E2eWorld) -> anyhow::Result<()> {
    world.connect("").await
}

#[given("a script that reads 30 issues in a loop and prints only how many are open")]
fn counting_script(world: &mut E2eWorld) {
    COUNT_OPEN_ISSUES.clone_into(&mut world.script);
}

#[given("a script whose third line fails")]
async fn failing_script(world: &mut E2eWorld) -> anyhow::Result<()> {
    THIRD_LINE_FAILS.clone_into(&mut world.script);
    world.connect("").await
}

#[given("the time limit is 2 seconds")]
async fn short_limit(world: &mut E2eWorld) -> anyhow::Result<()> {
    "[limits]\ntimeout_seconds = 2\n\n".clone_into(&mut world.limits);
    world.connect("").await
}

#[given("a script that loops forever")]
fn endless_script(world: &mut E2eWorld) {
    ENDLESS.clone_into(&mut world.script);
}

#[when("the user runs the preparation command")]
async fn prepare(world: &mut E2eWorld) -> anyhow::Result<()> {
    world.last_run = Some(mac::preparation().await?.clone());
    Ok(())
}

#[when("the agent runs a script")]
async fn run_any_script(world: &mut E2eWorld) -> anyhow::Result<()> {
    "print(1)".clone_into(&mut world.script);
    run(world).await
}

#[when("the agent runs the script")]
async fn run(world: &mut E2eWorld) -> anyhow::Result<()> {
    let script = world.script.clone();
    let start = Instant::now();
    let answer = world.agent()?.run(&script).await?;
    world.took = start.elapsed();
    world.answers.push(answer);
    Ok(())
}

#[then("it ends well and a script can run")]
async fn script_can_run(world: &mut E2eWorld) -> anyhow::Result<()> {
    let setup = world.last_run.as_ref().context("nobody prepared")?;
    let printed = String::from_utf8_lossy(&setup.stdout);
    ensure!(setup.status.success(), "{setup:?}");
    ensure!(
        printed.starts_with(concat!(
            "✓ VM runtime     microsandbox 0.8.5, hash checked\n",
            "✓ Python image   Python 3.14.11\n",
            "✓ Test script    ran in a sandbox\n",
            "\nReady. Next:\n"
        )),
        "{printed}"
    );
    world.connect("").await?;
    run_any_script(world).await?;
    ensure!(world.success()? == ["1\n"], "{:?}", world.answers);
    Ok(())
}

#[then("the agent gets a failure that names the preparation command")]
fn names_the_preparation(world: &mut E2eWorld) -> anyhow::Result<()> {
    let expected = "The files for running scripts are missing. \
                    Ask the user to run: codemode-sandbox setup";
    let texts = world.failure()?;
    ensure!(texts == [expected], "{texts:?}");
    Ok(())
}

#[then("nothing is fetched")]
fn nothing_is_fetched(_world: &mut E2eWorld) -> anyhow::Result<()> {
    let runtime = mac::bare_home()?.join("runtime/0.8.5");
    for name in ["bin", "lib", "ready.toml"] {
        ensure!(!fs::exists(runtime.join(name))?, "{name} is there");
    }
    Ok(())
}

#[then("the agent gets that number as a success")]
fn gets_the_number(world: &mut E2eWorld) -> anyhow::Result<()> {
    let texts = world.success()?;
    ensure!(
        texts.first().map(String::as_str) == Some("17\n"),
        "{texts:?}"
    );
    Ok(())
}

#[then("the issues themselves are not in the answer")]
fn no_issue_is_shown(world: &mut E2eWorld) -> anyhow::Result<()> {
    let texts = world.success()?;
    ensure!(texts.len() == 1, "{texts:?}");
    ensure!(!texts.concat().contains("Issue"), "{texts:?}");
    Ok(())
}

#[then("the agent gets a failure")]
fn is_failure(world: &mut E2eWorld) -> anyhow::Result<()> {
    let text = world.failure()?.concat();
    ensure!(
        text.starts_with("The script failed (exit code 1)."),
        "{text}"
    );
    Ok(())
}

#[then("the message holds the error text, the line number and what the script had printed")]
fn error_is_told(world: &mut E2eWorld) -> anyhow::Result<()> {
    let text = world.failure()?.concat();
    for part in [
        "File \"script.py\", line 3, in <module>",
        "NameError: name 'pages' is not defined",
        "Printed before the failure:\nreading page 1",
    ] {
        ensure!(text.contains(part), "no {part:?} in {text}");
    }
    Ok(())
}

#[then("the agent gets a failure that names the limit within 5 seconds")]
fn limit_is_told(world: &mut E2eWorld) -> anyhow::Result<()> {
    let text = world.failure()?.concat();
    ensure!(
        text == "The script was stopped: it ran longer than its limit of 2 seconds.",
        "{text}"
    );
    ensure!(world.took < LIMIT_IS_TOLD_WITHIN, "took {:?}", world.took);
    Ok(())
}

#[then("the sandbox of the script is gone")]
#[then("no sandbox of it is left")]
async fn no_sandbox(_world: &mut E2eWorld) -> anyhow::Result<()> {
    let vms = mac::vms().await?;
    ensure!(vms.is_empty(), "{vms:?}");
    let left = mac::saved_sandboxes()?;
    ensure!(left.is_empty(), "{left:?}");
    Ok(())
}
