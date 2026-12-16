use clap::error::ErrorKind;

use super::definition;

fn error_kind(arguments: &[&str]) -> ErrorKind {
    definition()
        .try_get_matches_from(arguments)
        .expect_err("these arguments must not select a command")
        .kind()
}

#[test]
fn lists_the_version_and_help_commands() {
    let definition = definition();

    let names: Vec<_> = definition
        .get_subcommands()
        .map(clap::Command::get_name)
        .collect();

    assert_eq!(names, ["version", "help"]);
}

#[test]
fn carries_the_version_of_the_package() {
    assert_eq!(definition().get_version(), Some(env!("CARGO_PKG_VERSION")));
}

#[test]
fn selects_the_version_command() {
    let matches = definition()
        .try_get_matches_from(["codemode-sandbox", "version"])
        .expect("the version command exists");

    assert_eq!(matches.subcommand_name(), Some("version"));
}

#[test]
fn refuses_an_unknown_command() {
    assert_eq!(
        error_kind(&["codemode-sandbox", "launch"]),
        ErrorKind::InvalidSubcommand
    );
}

#[test]
fn shows_the_help_when_no_command_is_given() {
    assert_eq!(
        error_kind(&["codemode-sandbox"]),
        ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand
    );
}
