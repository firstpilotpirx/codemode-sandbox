//! The command line of the program.

use clap::{Command, CommandFactory, Parser, Subcommand};

const ABOUT: &str = "\
Run one script that calls many MCP tools, inside an isolated microVM

Early stage: this version cannot run scripts yet.";

const HELP_COMMAND_ABOUT: &str = "Print this list, or the help of one command";

#[derive(Debug, Parser)]
#[command(version, about = ABOUT)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) command: CliCommand,
}

#[derive(Debug, Subcommand)]
pub(crate) enum CliCommand {
    /// Print the program's name and version
    Version,
}

/// The program's name, options and commands.
pub(crate) fn definition() -> Command {
    let mut definition = Cli::command();
    // WHY: clap adds its `help` command while building, so its text can only change after that.
    definition.build();
    definition.mut_subcommand("help", |help| help.about(HELP_COMMAND_ABOUT))
}

#[cfg(test)]
#[path = "cli_test.rs"]
mod cli_test;
