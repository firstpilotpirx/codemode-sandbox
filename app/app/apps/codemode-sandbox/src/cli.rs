//! The command line of the program.

use clap::{Command, CommandFactory, Parser, Subcommand};

const ABOUT: &str = "Run one script that calls many MCP tools, inside an isolated microVM";
const FILES: &str = "Files: ~/.codemode-sandbox (change with CODEMODE_SANDBOX_HOME)";
const HELP_COMMAND_ABOUT: &str = "Print this list, or the help of one command";

#[derive(Debug, Parser)]
#[command(version, about = ABOUT, after_help = FILES)]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) command: CliCommand,
}

#[derive(Debug, Subcommand)]
pub(crate) enum CliCommand {
    /// Download what is needed to run scripts (once, about 100 MB)
    Setup,
    /// Run as an MCP server; an AI agent starts this, not you
    Serve,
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
