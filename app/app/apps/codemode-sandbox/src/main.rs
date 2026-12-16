//! The `codemode-sandbox` program: reads the arguments and runs the command.

mod cli;

use std::io::{self, Write};

use clap::FromArgMatches;

use crate::cli::{Cli, CliCommand};

fn main() -> io::Result<()> {
    let mut definition = cli::definition();
    let arguments = definition.get_matches_mut();
    let cli = Cli::from_arg_matches(&arguments).unwrap_or_else(|error| error.exit());

    match cli.command {
        CliCommand::Version => write!(io::stdout(), "{}", definition.render_version()),
    }
}
