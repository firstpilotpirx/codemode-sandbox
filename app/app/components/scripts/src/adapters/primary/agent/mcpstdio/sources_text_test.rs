use super::{no_sources_text, unavailable_text};
use crate::core::mod_test::two_sources;

#[test]
fn without_sources_the_text_shows_the_file_and_an_entry() {
    let text = no_sources_text("~/settings.toml");

    assert!(
        text.starts_with("No source is connected. To add one, ask the user to write it into ~/settings.toml, for example:\n\n[[sources]]\n"),
        "{text}"
    );
    assert!(text.contains("env_from = {"), "{text}");
}

#[test]
fn a_missing_source_is_named_with_the_reason() {
    assert_eq!(
        unavailable_text(&two_sources().unavailable),
        "\n\nNot available: source \"jira\" did not start: command not found: jira-mcp"
    );
}

#[test]
fn nothing_is_added_when_every_source_works() {
    assert_eq!(unavailable_text(&[]), "");
}
