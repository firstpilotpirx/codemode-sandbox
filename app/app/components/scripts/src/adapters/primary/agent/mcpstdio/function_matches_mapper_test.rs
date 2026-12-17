use super::matches_text;
use crate::core::application::search_functions_use_case::FunctionMatchesValueObject;
use crate::core::mod_test::{function, two_sources};

fn matches() -> FunctionMatchesValueObject {
    FunctionMatchesValueObject {
        functions: vec![
            function("search_issues", "Search issues in repositories\nSlowly."),
            function("get_issue", "Get one issue with its text"),
            function("plain", ""),
        ],
        connected: vec!["github".to_owned()],
        unavailable: two_sources().unavailable,
        has_no_sources: false,
    }
}

#[test]
fn shows_names_and_one_line_each_then_the_missing_source() {
    assert_eq!(
        matches_text("issue search", &matches(), "settings.toml"),
        [
            "github.search_issues   Search issues in repositories",
            "github.get_issue       Get one issue with its text",
            "github.plain",
            "",
            "Not available: source \"jira\" did not start: command not found: jira-mcp"
        ]
        .join("\n")
    );
}

#[test]
fn nothing_found_names_the_connected_sources() {
    let found = FunctionMatchesValueObject {
        functions: Vec::new(),
        connected: vec!["github".to_owned(), "tracker".to_owned()],
        unavailable: Vec::new(),
        has_no_sources: false,
    };

    assert_eq!(
        matches_text("zebra", &found, "settings.toml"),
        "No function matches \"zebra\". Connected sources: github, tracker."
    );
}

#[test]
fn nothing_found_and_no_source_connected() {
    let found = FunctionMatchesValueObject {
        functions: Vec::new(),
        connected: Vec::new(),
        ..matches()
    };

    let text = matches_text("zebra", &found, "settings.toml");

    assert!(
        text.starts_with(
            "No function matches \"zebra\". Connected sources: none.\n\nNot available"
        ),
        "{text}"
    );
}

#[test]
fn without_sources_the_text_says_how_to_add_one() {
    let found = FunctionMatchesValueObject {
        functions: Vec::new(),
        connected: Vec::new(),
        unavailable: Vec::new(),
        has_no_sources: true,
    };

    let text = matches_text("issue", &found, "~/settings.toml");

    assert!(text.starts_with("No source is connected."), "{text}");
    assert!(text.contains("~/settings.toml"), "{text}");
}
