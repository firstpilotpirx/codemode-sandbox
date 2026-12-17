use serde_json::Value;

use crate::core::domain::{
    json_text_value_object::JsonTextValueObject, tool_value_object::ToolValueObject,
};

/// Reads one entry of a source's tool list. An entry without a name is no tool.
pub(super) fn tool_from(entry: &Value) -> Option<ToolValueObject> {
    let text = |field: &str| entry[field].as_str().map(str::to_owned);
    let schema = |field: &str| {
        let schema = entry.get(field).filter(|schema| schema.is_object())?;
        Some(JsonTextValueObject::from_checked(schema.to_string()))
    };
    Some(ToolValueObject {
        name: text("name")?,
        description: text("description")
            .or_else(|| text("title"))
            .unwrap_or_default(),
        input_schema: schema("inputSchema"),
        output_schema: schema("outputSchema"),
    })
}

#[cfg(test)]
#[path = "tool_mapper_test.rs"]
mod tool_mapper_test;
