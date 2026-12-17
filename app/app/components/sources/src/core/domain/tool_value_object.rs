use super::json_text_value_object::JsonTextValueObject;

/// One tool as its source describes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ToolValueObject {
    /// The source's own name for it, used in a call.
    pub(crate) name: String,
    pub(crate) description: String,
    pub(crate) input_schema: Option<JsonTextValueObject>,
    pub(crate) output_schema: Option<JsonTextValueObject>,
}

#[cfg(test)]
#[path = "tool_value_object_test.rs"]
mod tool_value_object_test;
