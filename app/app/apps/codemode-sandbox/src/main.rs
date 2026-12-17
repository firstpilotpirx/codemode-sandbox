//! The `codemode-sandbox` program: reads the arguments and runs the command.

mod cli;
mod commands;
mod end_signal;
mod environment;
mod program_folder;

use std::io::{self, Write};
use std::process::ExitCode;

use clap::{Command, FromArgMatches};
use tokio::runtime::Runtime;

use crate::cli::{Cli, CliCommand};
use crate::environment::Environment;

/// Trouble worth a line on the error stream, unless `RUST_LOG` asks for more or less.
const USUAL_LOG: &str = "warn";

fn main() -> io::Result<ExitCode> {
    let mut definition = cli::definition();
    let arguments = definition.get_matches_mut();
    let cli = Cli::from_arg_matches(&arguments).unwrap_or_else(|error| error.exit());
    if matches!(cli.command, CliCommand::Version) {
        return print_version(&definition);
    }
    run_to_end(&cli.command)
}

fn print_version(definition: &Command) -> io::Result<ExitCode> {
    write!(io::stdout(), "{}", definition.render_version())?;
    Ok(ExitCode::SUCCESS)
}

fn run_to_end(command: &CliCommand) -> io::Result<ExitCode> {
    let log = env_logger::Env::default().default_filter_or(USUAL_LOG);
    env_logger::Builder::from_env(log).init();
    let environment = Environment::read();
    let runtime = Runtime::new()?;
    let outcome = runtime.block_on(run(command, &environment));
    // WHY: a read of standard input cannot be stopped; waiting for it would keep the program alive.
    runtime.shutdown_background();
    let ended_well = outcome.unwrap_or_else(|error| complain(&error, &environment));
    Ok(exit_code(ended_well))
}

async fn run(command: &CliCommand, environment: &Environment) -> anyhow::Result<bool> {
    if matches!(command, CliCommand::Setup) {
        return commands::setup(environment).await;
    }
    commands::serve(environment).await
}

/// Tells the user; a closed error stream must not hide that the program failed.
fn complain(error: &anyhow::Error, environment: &Environment) -> bool {
    let text = commands::error_text(error, environment);
    io::stderr().write_all(text.as_bytes()).ok();
    false
}

fn exit_code(ended_well: bool) -> ExitCode {
    if ended_well {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}
