use std::time::Duration;

use anyhow::{Context, ensure};
use cucumber::{given, then, when};
use sources::FunctionCallErrorKindEnum;

use crate::{
    SourcesWorld,
    support::{TestSources, source_entry, test_source},
};

const SCRIPT_LIMIT: Duration = Duration::from_secs(3);
const KEY_VALUE: &str = "test-key-value";

fn set_source(world: &mut SourcesWorld, function: &str, arguments: &str) -> anyhow::Result<()> {
    let settings = source_entry("github", &test_source()?, "");
    world.sources = Some(TestSources::new(&settings, &[])?);
    function.clone_into(&mut world.function);
    arguments.clone_into(&mut world.arguments);
    Ok(())
}

#[given("a source named in the settings")]
fn source_in_the_settings(world: &mut SourcesWorld) -> anyhow::Result<()> {
    set_source(world, "github.page", r#"{"page-size":5}"#)
}

#[given("a source whose process has died")]
async fn source_has_died(world: &mut SourcesWorld) -> anyhow::Result<()> {
    set_source(world, "github.page", r#"{"page-size":5}"#)?;
    let sources = world.sources.as_ref().context("no source is set")?;
    let error = sources
        .gateway
        .call_function("github.end", "{}", SCRIPT_LIMIT)
        .await
        .err()
        .context("the source still answers")?;
    ensure!(
        error.kind == FunctionCallErrorKindEnum::SourceUnavailable,
        "{error:?}"
    );
    ensure!(
        error.message.contains("\"github\""),
        "the source is not named: {error}"
    );
    Ok(())
}

#[given("a source that never answers")]
fn source_never_answers(world: &mut SourcesWorld) -> anyhow::Result<()> {
    set_source(world, "github.slow", r#"{"seconds":600}"#)
}

#[given("a settings file with an unknown entry")]
fn settings_with_unknown_entry(world: &mut SourcesWorld) -> anyhow::Result<()> {
    world.sources = Some(TestSources::new("[limits]\ntimeout_secs = 5\n", &[])?);
    Ok(())
}

#[given("a settings file that holds the value of a key")]
fn settings_with_key(world: &mut SourcesWorld) -> anyhow::Result<()> {
    let entry = format!("env = {{ GITHUB_TOKEN = \"{KEY_VALUE}\" }}");
    let settings = source_entry("github", "server".as_ref(), &entry);
    world.sources = Some(TestSources::new(&settings, &[])?);
    Ok(())
}

#[when("a script calls one of its functions")]
async fn script_calls(world: &mut SourcesWorld) -> anyhow::Result<()> {
    let sources = world.sources.as_ref().context("no source is set")?;
    let started = tokio::time::Instant::now();
    let answer = sources
        .gateway
        .call_function(&world.function, &world.arguments, SCRIPT_LIMIT)
        .await;
    world.took = started.elapsed();
    world.answer = Some(answer);
    Ok(())
}

#[when("the program starts")]
async fn program_starts(world: &mut SourcesWorld) -> anyhow::Result<()> {
    let sources = world.sources.as_ref().context("no settings are set")?;
    world.mistake = sources.gateway.read_limits().await.err();
    Ok(())
}

#[then("the source gets the call with the script's parameters and the script gets the answer")]
#[then("the source is started again and the call is answered")]
fn call_is_answered(world: &mut SourcesWorld) -> anyhow::Result<()> {
    let answer = world.answer.as_ref().context("nobody called")?;
    ensure!(
        answer.as_deref() == Ok(world.arguments.as_str()),
        "answer: {answer:?}"
    );
    Ok(())
}

#[then("the script gets an error that names the source and the waiting time")]
fn error_names_source_and_time(world: &mut SourcesWorld) -> anyhow::Result<()> {
    let answer = world.answer.as_ref().context("nobody called")?;
    let error = answer.as_ref().err().context("the source answered")?;
    ensure!(
        error.kind == FunctionCallErrorKindEnum::SourceTimeout,
        "{error:?}"
    );
    ensure!(
        error.message == "source \"github\" did not answer within 2.5 seconds",
        "message: {}",
        error.message
    );
    Ok(())
}

#[then("the error comes before the script's own time limit")]
fn error_comes_in_time(world: &mut SourcesWorld) -> anyhow::Result<()> {
    ensure!(world.took < SCRIPT_LIMIT, "it took {:?}", world.took);
    Ok(())
}

#[then("it stops with a message that names the file, the line and the unknown entry")]
fn mistake_is_named(world: &mut SourcesWorld) -> anyhow::Result<()> {
    let mistake = world
        .mistake
        .as_ref()
        .context("the program started")?
        .to_string();
    ensure!(
        mistake.contains("settings.toml, line 2: unknown entry `timeout_secs`"),
        "{mistake}"
    );
    Ok(())
}

#[then("it stops with a message that says how to give a key instead")]
fn way_for_a_key_is_shown(world: &mut SourcesWorld) -> anyhow::Result<()> {
    let mistake = world
        .mistake
        .as_ref()
        .context("the program started")?
        .to_string();
    ensure!(
        mistake.contains("env_from = { GITHUB_TOKEN = \"GITHUB_TOKEN\" }"),
        "no way is shown: {mistake}"
    );
    Ok(())
}

#[then("the message does not repeat the value")]
fn value_is_not_repeated(world: &mut SourcesWorld) -> anyhow::Result<()> {
    let mistake = world
        .mistake
        .as_ref()
        .context("the program started")?
        .to_string();
    ensure!(!mistake.contains(KEY_VALUE), "the value is repeated");
    Ok(())
}
