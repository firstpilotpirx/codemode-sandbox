use rmcp::model::{CallToolResult, ContentBlock};
use serde_json::Value;

use crate::core::domain::json_text_value_object::JsonTextValueObject;

const REFUSED_WITHOUT_REASON: &str = "the source refused the call and gave no reason";

/// The answer as the script gets it, or the source's own error text.
pub(super) fn answer_from(result: CallToolResult) -> Result<JsonTextValueObject, String> {
    if result.is_error == Some(true) {
        return Err(refusal_text(&result));
    }
    let value = result
        .structured_content
        .unwrap_or_else(|| value_of_parts(&result.content));
    Ok(JsonTextValueObject::from_checked(value.to_string()))
}

fn refusal_text(result: &CallToolResult) -> String {
    let texts: Vec<&str> = result.content.iter().filter_map(text_of).collect();
    if !texts.is_empty() {
        return texts.join("\n");
    }
    result
        .structured_content
        .as_ref()
        .map_or_else(|| REFUSED_WITHOUT_REASON.to_owned(), Value::to_string)
}

fn value_of_parts(parts: &[ContentBlock]) -> Value {
    only_text_of(parts).map_or_else(|| serde_json::json!(parts), value_of_text)
}

fn only_text_of(parts: &[ContentBlock]) -> Option<&str> {
    match parts {
        [part] => text_of(part),
        _ => None,
    }
}

/// Only an object or a list is read; a text such as `123` stays a text.
fn value_of_text(text: &str) -> Value {
    serde_json::from_str(text)
        .ok()
        .filter(is_object_or_list)
        .unwrap_or_else(|| Value::String(text.to_owned()))
}

fn is_object_or_list(value: &Value) -> bool {
    value.is_object() || value.is_array()
}

fn text_of(part: &ContentBlock) -> Option<&str> {
    part.as_text().map(|text| text.text.as_str())
}

#[cfg(test)]
#[path = "answer_mapper_test.rs"]
mod answer_mapper_test;
