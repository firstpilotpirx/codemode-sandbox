//! Every function of every source.

use crate::core::domain::function_value_object::FunctionValueObject;

/// A source that could not be reached, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnavailableSourceValueObject {
    pub name: String,
    pub reason: String,
}

/// What the sources offer at this moment.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FunctionCatalogValueObject {
    pub functions: Vec<FunctionValueObject>,
    /// The names of the sources that answered, functions or not.
    pub connected: Vec<String>,
    pub unavailable: Vec<UnavailableSourceValueObject>,
}

impl FunctionCatalogValueObject {
    /// Whether the settings name no source at all.
    #[must_use]
    pub fn has_no_sources(&self) -> bool {
        self.connected.is_empty() && self.unavailable.is_empty()
    }
}

#[cfg(test)]
#[path = "function_catalog_value_object_test.rs"]
mod function_catalog_value_object_test;
