//! A script's call of a function.

/// What a script asks for; nothing in it is trusted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionCallValueObject {
    /// The function's id as the script wrote it.
    pub function: String,
    /// The arguments as JSON text.
    pub arguments: String,
}

/// What kind of trouble a call met, printed as the word a script reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum CallErrorKindEnum {
    /// The source answered with an error.
    #[error("refused")]
    Refused,
    /// The source did not answer in time.
    #[error("no_answer")]
    NoAnswer,
    /// The source could not be started or ended.
    #[error("source_unavailable")]
    SourceUnavailable,
    #[error("unknown_function")]
    UnknownFunction,
    /// The call itself could not be read.
    #[error("bad_request")]
    BadRequest,
    /// The call passed one of the program's limits.
    #[error("limit_passed")]
    LimitPassed,
    /// The settings hold a mistake.
    #[error("settings")]
    Settings,
}

/// A call that gave no answer.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{function}: {message}")]
pub struct CallError {
    pub kind: CallErrorKindEnum,
    pub function: String,
    pub message: String,
}

#[cfg(test)]
#[path = "function_call_value_object_test.rs"]
mod function_call_value_object_test;
