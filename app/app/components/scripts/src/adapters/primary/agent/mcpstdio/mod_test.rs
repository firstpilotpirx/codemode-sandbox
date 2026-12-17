//! What the tests of the agent's tools share.

use rmcp::model::{CallToolResult, JsonObject};
use serde_json::{Value, from_value};

pub(super) fn arguments(value: Value) -> JsonObject {
    from_value(value).unwrap()
}

/// The text parts of an answer.
pub(super) fn texts(answer: &CallToolResult) -> Vec<&str> {
    answer
        .content
        .iter()
        .map(|part| part.as_text().unwrap().text.as_str())
        .collect()
}
