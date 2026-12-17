use super::{function_id_value_object::FunctionIdValueObject, tool_value_object::ToolValueObject};

/// A tool under the id a script calls it by.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FunctionValueObject {
    pub(crate) id: FunctionIdValueObject,
    pub(crate) tool: ToolValueObject,
}

#[cfg(test)]
#[path = "function_value_object_test.rs"]
mod function_value_object_test;
