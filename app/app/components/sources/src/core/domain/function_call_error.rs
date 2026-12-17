use super::function_call_error_kind_enum::FunctionCallErrorKindEnum;

/// A call that brought no answer.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{function}: {message}")]
pub struct FunctionCallError {
    /// Why there is no answer.
    pub kind: FunctionCallErrorKindEnum,
    /// The function's id, as the script wrote it.
    pub function: String,
    /// What went wrong; the source's own text when the source refused the call.
    pub message: String,
}

#[cfg(test)]
#[path = "function_call_error_test.rs"]
mod function_call_error_test;
