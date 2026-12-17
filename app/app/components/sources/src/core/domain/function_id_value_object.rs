use std::fmt;

use super::source_name_value_object::SourceNameValueObject;

const SEPARATOR: char = '.';

/// What a script writes after `sdk.`: the source's name, a dot and the function's name.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct FunctionIdValueObject(String);

impl FunctionIdValueObject {
    /// The id of a source's tool, every character a script cannot write replaced by `_`.
    pub(crate) fn of_tool(source: &SourceNameValueObject, tool: &str) -> Self {
        let name: String = tool
            .chars()
            .map(|character| {
                if character.is_ascii_alphanumeric() {
                    character
                } else {
                    '_'
                }
            })
            .collect();
        Self(format!("{source}{SEPARATOR}{name}"))
    }

    /// The same id for the tool that came as the `number`th with this name.
    pub(crate) fn numbered(&self, number: usize) -> Self {
        Self(format!("{}_{number}", self.0))
    }

    /// The name of the source, when the id has the form of one.
    pub(crate) fn source(&self) -> Option<&str> {
        self.0.split_once(SEPARATOR).map(|(source, _)| source)
    }
}

impl From<String> for FunctionIdValueObject {
    fn from(id: String) -> Self {
        Self(id)
    }
}

impl fmt::Display for FunctionIdValueObject {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
#[path = "function_id_value_object_test.rs"]
mod function_id_value_object_test;
