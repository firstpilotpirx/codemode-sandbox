use serde_json::json;

use super::tool_from;
use crate::core::domain::json_text_value_object::JsonTextValueObject;

#[test]
fn a_tool_is_read_with_its_schemas() {
    let entry = json!({
        "name": "get-issue",
        "description": "Get one issue",
        "inputSchema": { "type": "object" },
        "outputSchema": { "type": "array" }
    });

    let tool = tool_from(&entry).unwrap();

    assert_eq!(tool.name, "get-issue");
    assert_eq!(tool.description, "Get one issue");
    assert_eq!(tool.input_schema.unwrap().as_str(), r#"{"type":"object"}"#);
    assert_eq!(tool.output_schema.unwrap().as_str(), r#"{"type":"array"}"#);
}

#[test]
fn a_tool_may_come_without_a_schema_and_a_description() {
    let tool = tool_from(&json!({ "name": "ping", "title": "Say hello" })).unwrap();

    assert_eq!(tool.description, "Say hello");
    assert_eq!(tool.input_schema, None::<JsonTextValueObject>);
    assert_eq!(
        tool_from(&json!({ "name": "ping" })).unwrap().description,
        ""
    );
}

#[test]
fn an_entry_without_a_name_is_left_out() {
    assert_eq!(tool_from(&json!({ "description": "?" })), None);
}
