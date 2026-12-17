use super::SourceUnavailableError;

#[test]
fn the_text_is_the_reason() {
    let error = SourceUnavailableError("command not found: jira-mcp".to_owned());

    assert_eq!(error.to_string(), "command not found: jira-mcp");
}
