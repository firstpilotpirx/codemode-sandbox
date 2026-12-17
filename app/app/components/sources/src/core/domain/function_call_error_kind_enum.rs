/// Why a call brought no answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FunctionCallErrorKindEnum {
    /// The settings file holds a mistake.
    Settings,
    /// No connected source has this function.
    UnknownFunction,
    /// The arguments are not a JSON object.
    InvalidArguments,
    /// The source did not start, or it ended before it answered.
    SourceUnavailable,
    /// The source did not answer within the waiting time.
    SourceTimeout,
    /// The source refused the call.
    SourceError,
}

impl FunctionCallErrorKindEnum {
    /// The name a script sees.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Settings => "settings",
            Self::UnknownFunction => "unknown_function",
            Self::InvalidArguments => "invalid_arguments",
            Self::SourceUnavailable => "source_unavailable",
            Self::SourceTimeout => "source_timeout",
            Self::SourceError => "source_error",
        }
    }
}

#[cfg(test)]
#[path = "function_call_error_kind_enum_test.rs"]
mod function_call_error_kind_enum_test;
