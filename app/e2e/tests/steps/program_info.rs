use std::{env, process::Command};

use anyhow::{Context, ensure};
use cucumber::{given, then, when};

use crate::E2eWorld;

const PROGRAM_NAME: &str = "codemode-sandbox";

#[given("the program is built")]
fn program_is_built(world: &mut E2eWorld) -> anyhow::Result<()> {
    let program = env::var("SUT_BIN").context("SUT_BIN must hold the program's path")?;
    world.program = Some(program);
    Ok(())
}

#[when("the user asks for its version with the option")]
fn ask_version_by_option(world: &mut E2eWorld) -> anyhow::Result<()> {
    run(world, "--version")
}

#[when("the user asks for its version with the command")]
fn ask_version_by_command(world: &mut E2eWorld) -> anyhow::Result<()> {
    run(world, "version")
}

#[when("the user runs a command that does not exist")]
fn run_unknown_command(world: &mut E2eWorld) -> anyhow::Result<()> {
    run(world, "launch")
}

#[then("the program prints its name and the version of the release it was built from")]
fn prints_name_and_version(world: &mut E2eWorld) -> anyhow::Result<()> {
    let version = env::var("EXPECTED_VERSION").context("EXPECTED_VERSION must hold the version")?;
    let last_run = world.last_run.as_ref().context("the program never ran")?;
    let printed = String::from_utf8_lossy(&last_run.stdout);

    ensure!(last_run.status.success(), "the run failed: {last_run:?}");
    ensure!(
        printed == format!("{PROGRAM_NAME} {version}\n"),
        "printed {printed:?}, expected version {version}"
    );
    Ok(())
}

#[then("the program says that the command is unknown and how to see the list")]
fn says_command_is_unknown(world: &mut E2eWorld) -> anyhow::Result<()> {
    let last_run = world.last_run.as_ref().context("the program never ran")?;
    let message = String::from_utf8_lossy(&last_run.stderr);

    ensure!(
        message.contains("unrecognized subcommand 'launch'"),
        "the message does not name the command: {message:?}"
    );
    ensure!(
        message.contains("try '--help'"),
        "the message does not say how to see the list: {message:?}"
    );
    Ok(())
}

#[then("the run counts as failed")]
fn run_counts_as_failed(world: &mut E2eWorld) -> anyhow::Result<()> {
    let last_run = world.last_run.as_ref().context("the program never ran")?;

    ensure!(!last_run.status.success(), "the run passed: {last_run:?}");
    Ok(())
}

fn run(world: &mut E2eWorld, argument: &str) -> anyhow::Result<()> {
    let program = world.program.as_ref().context("no program to run")?;
    let output = Command::new(program)
        .arg(argument)
        .output()
        .with_context(|| format!("cannot start {program}"))?;
    world.last_run = Some(output);
    Ok(())
}
