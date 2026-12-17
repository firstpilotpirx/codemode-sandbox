//! A function of a source.

use crate::core::domain::function_id_value_object::FunctionIdValueObject;
use crate::core::domain::schema_value_object::SchemaValueObject;

/// What a source says about one of its functions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionValueObject {
    pub id: FunctionIdValueObject,
    pub description: String,
    pub parameters: Option<SchemaValueObject>,
    pub answer: Option<SchemaValueObject>,
}

impl FunctionValueObject {
    /// The first line of the description that says something.
    #[must_use]
    pub fn summary(&self) -> &str {
        self.description
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .unwrap_or_default()
    }
}

#[cfg(test)]
#[path = "function_value_object_test.rs"]
mod function_value_object_test;
