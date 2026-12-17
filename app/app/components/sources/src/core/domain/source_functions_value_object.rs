use super::{
    function_value_object::FunctionValueObject, source_name_value_object::SourceNameValueObject,
    source_unavailable_error::SourceUnavailableError,
};

/// What one source offers, or why it offers nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct SourceFunctionsValueObject {
    pub(crate) source: SourceNameValueObject,
    pub(crate) functions: Result<Vec<FunctionValueObject>, SourceUnavailableError>,
}

#[cfg(test)]
#[path = "source_functions_value_object_test.rs"]
mod source_functions_value_object_test;
