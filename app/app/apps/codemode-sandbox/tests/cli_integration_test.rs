//! Runs the built program and checks every text it prints, word for word.

use std::{io, process::Command};

const HELP: &str = concat!(
    "Run one script that calls many MCP tools, inside an isolated microVM\n",
    "\n",
    "Usage: codemode-sandbox <COMMAND>\n",
    "\n",
    "Commands:\n",
    "  setup    Download what is needed to run scripts (once, about 100 MB)\n",
    "  serve    Run as an MCP server; an AI agent starts this, not you\n",
    "  version  Print the program's name and version\n",
    "  help     Print this list, or the help of one command\n",
    "\n",
    "Options:\n",
    "  -h, --help     Print help\n",
    "  -V, --version  Print version\n",
    "\n",
    "Files: ~/.codemode-sandbox (change with CODEMODE_SANDBOX_HOME)\n",
);

const UNKNOWN_COMMAND: &str = "\
error: unrecognized subcommand 'launch'

Usage: codemode-sandbox <COMMAND>

For more information, try '--help'.
";

const VERSION: &str = concat!("codemode-sandbox ", env!("CARGO_PKG_VERSION"), "\n");

const USAGE_ERROR: i32 = 2;

/// What one run left behind.
#[derive(Debug, PartialEq)]
struct Run {
    printed: String,
    complained: String,
    exit_code: Option<i32>,
}

impl Run {
    fn success(printed: &str) -> Self {
        Self {
            printed: printed.to_owned(),
            complained: String::new(),
            exit_code: Some(0),
        }
    }

    fn refusal(complained: &str) -> Self {
        Self {
            printed: String::new(),
            complained: complained.to_owned(),
            exit_code: Some(USAGE_ERROR),
        }
    }
}

fn run(arguments: &[&str]) -> io::Result<Run> {
    let output = Command::new(env!("CARGO_BIN_EXE_codemode-sandbox"))
        .args(arguments)
        .output()?;
    Ok(Run {
        printed: String::from_utf8_lossy(&output.stdout).into_owned(),
        complained: String::from_utf8_lossy(&output.stderr).into_owned(),
        exit_code: output.status.code(),
    })
}

#[test]
fn prints_the_version_for_the_option_and_the_command() {
    let expected = Run::success(VERSION);

    assert_eq!(run(&["--version"]).unwrap(), expected);
    assert_eq!(run(&["version"]).unwrap(), expected);
}

#[test]
fn prints_the_help_for_the_options_and_the_command() {
    let expected = Run::success(HELP);

    assert_eq!(run(&["--help"]).unwrap(), expected);
    assert_eq!(run(&["-h"]).unwrap(), expected);
    assert_eq!(run(&["help"]).unwrap(), expected);
}

#[test]
fn prints_the_help_of_one_command() {
    let help = run(&["help", "version"]).unwrap();

    assert!(
        help.printed
            .starts_with("Print the program's name and version\n"),
        "{help:?}"
    );
    assert_eq!(help.exit_code, Some(0));
}

#[test]
fn refuses_an_unknown_command_on_the_error_stream() {
    assert_eq!(run(&["launch"]).unwrap(), Run::refusal(UNKNOWN_COMMAND));
}

#[test]
fn shows_the_help_and_fails_when_no_command_is_given() {
    assert_eq!(run(&[]).unwrap(), Run::refusal(HELP));
}
