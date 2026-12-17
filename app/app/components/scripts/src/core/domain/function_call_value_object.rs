//! A script's call of a function.

use std::fmt::{self, Display, Formatter};

/// What a script asks for; nothing in it is trusted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionCallValueObject {
    /// The function's id as the script wrote it.
    pub function: String,
    /// The arguments as JSON text.
    pub arguments: String,
}

/// What kind of trouble a call met.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CallErrorKindEnum {
    /// The source answered with an error.
    Refused,
    /// The source did not answer in time.
    NoAnswer,
    /// The source could not be started or ended.
    SourceUnavailable,
    UnknownFunction,
    /// The call itself could not be read.
    BadRequest,
    /// The call passed one of the program's limits.
    LimitPassed,
    /// The settings hold a mistake.
    Settings,
}

impl Display for CallErrorKindEnum {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Refused => "refused",
            Self::NoAnswer => "no_answer",
            Self::SourceUnavailable => "source_unavailable",
            Self::UnknownFunction => "unknown_function",
            Self::BadRequest => "bad_request",
            Self::LimitPassed => "limit_passed",
            Self::Settings => "settings",
        })
    }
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
