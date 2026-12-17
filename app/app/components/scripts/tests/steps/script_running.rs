use anyhow::{Context, ensure};
use cucumber::{given, then, when};
use serde_json::json;

use super::ScriptsWorld;
use crate::support::FakeScript;

const RESULT_LIMIT: usize = 65_536;
const LONG_RESULT: usize = 5_242_880;
const ONE_HOUR: u64 = 3600;

/// A text whose parts all differ, so that its beginning is no other part of it.
fn long_result() -> String {
    let lines: Vec<String> = (0..LONG_RESULT / 8)
        .map(|number| format!("{number:07}\n"))
        .collect();
    lines.concat()
}

#[given("a script that ends well and prints nothing")]
async fn silent_script(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    world.start("").await
}

#[given("a script that prints more than the result limit")]
async fn long_script(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    world.start("").await?;
    world.set_script(FakeScript {
        prints: long_result(),
        ..FakeScript::default()
    });
    Ok(())
}

#[given("a source that answers a call with an error")]
#[given("a source that answers one of three calls with an error")]
async fn refusing_source(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    world.start_with_source().await
}

#[given("the settings allow at most 10 minutes")]
async fn ten_minutes(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    world.start("[limits]\nmax_timeout_seconds = 600\n").await
}

#[when("the agent runs the script")]
async fn run(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    world.run_script().await
}

#[when("the agent runs a script that makes this call")]
async fn run_refused_call(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    world.set_script(FakeScript {
        calls: vec![("github.search_issues", "{\"query\":\"\"}")],
        ..FakeScript::default()
    });
    world.run_script().await
}

#[when("the agent runs a script that catches the error and prints the other two answers")]
async fn run_with_handled_error(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    world.set_script(FakeScript {
        calls: vec![
            ("github.page", "{\"page-size\":1}"),
            ("github.fail", "{}"),
            ("github.page", "{\"page-size\":2}"),
        ],
        catches_errors: true,
        ..FakeScript::default()
    });
    world.run_script().await
}

#[when("the agent runs a script with a limit of one hour")]
async fn run_for_an_hour(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    let arguments = json!({ "language": "python", "code": "pass", "timeout_seconds": ONE_HOUR });
    world.ask("run_script", arguments).await
}

#[then("the agent gets a success that says the script printed nothing")]
fn says_nothing_printed(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    let texts = world.success()?;
    ensure!(
        texts == ["[The script ended well and printed nothing.]"],
        "{texts:?}"
    );
    Ok(())
}

#[then("the agent gets the beginning of the result up to the limit")]
fn beginning_is_kept(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    let kept = &world.success()?[0];
    ensure!(kept.len() == RESULT_LIMIT, "{} bytes", kept.len());
    ensure!(
        long_result().starts_with(kept.as_str()),
        "not the beginning"
    );
    Ok(())
}

#[then("the answer says that it was cut, how long the whole result was, and to print less")]
fn cut_is_told(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    let note = world.success()?.get(1).context("no second part")?;
    ensure!(
        note == "[Cut: the script printed 5242880 bytes, the limit is 65536. Print less.]",
        "{note}"
    );
    Ok(())
}

#[then("the agent gets a failure")]
fn is_failure(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    let text = &world.failure()?[0];
    ensure!(
        text.starts_with("The script failed (exit code 1)."),
        "{text}"
    );
    Ok(())
}

#[then("the message holds the source's own error text and the name of the function")]
fn source_error_is_shown(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    let text = &world.failure()?[0];
    ensure!(
        text.ends_with("ToolError: github.search_issues: Validation Failed: query is empty"),
        "{text}"
    );
    Ok(())
}

#[then("the agent gets a success with the two answers")]
fn two_answers(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    let texts = world.success()?;
    ensure!(
        texts == ["{\"page-size\":1}\n{\"page-size\":2}\n"],
        "{texts:?}"
    );
    Ok(())
}

#[then("the agent gets a refusal that names the maximum")]
fn maximum_is_named(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    let text = &world.failure()?[0];
    ensure!(text.contains("above the maximum of 600 seconds"), "{text}");
    Ok(())
}

#[then("the script does not start")]
fn script_does_not_start(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    let events = world.host.events();
    ensure!(events == ["remove left over"], "{events:?}");
    Ok(())
}
