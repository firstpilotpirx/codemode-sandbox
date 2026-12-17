use serde_json::Value;

use crate::core::domain::{
    json_text_value_object::JsonTextValueObject, tool_value_object::ToolValueObject,
};

/// Reads one entry of a source's tool list. An entry without a name is no tool.
pub(super) fn tool_from(entry: &Value) -> Option<ToolValueObject> {
    Some(ToolValueObject {
        name: text_of(entry, "name")?,
        description: text_of(entry, "description")
            .or_else(|| text_of(entry, "title"))
            .unwrap_or_default(),
        input_schema: schema_of(entry, "inputSchema"),
        output_schema: schema_of(entry, "outputSchema"),
    })
}

fn text_of(entry: &Value, field: &str) -> Option<String> {
    entry[field].as_str().map(str::to_owned)
}

fn schema_of(entry: &Value, field: &str) -> Option<JsonTextValueObject> {
    let schema = entry.get(field).filter(|schema| schema.is_object())?;
    Some(JsonTextValueObject::from_checked(schema.to_string()))
}

#[cfg(test)]
#[path = "tool_mapper_test.rs"]
mod tool_mapper_test;
