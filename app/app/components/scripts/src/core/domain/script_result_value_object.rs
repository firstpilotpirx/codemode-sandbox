//! How a script ended and what it left to read.

use std::time::Duration;

use crate::core::domain::error_tail_value_object::ErrorTailValueObject;
use crate::core::domain::printed_output_value_object::PrintedOutputValueObject;

/// Why a script no longer runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScriptEndingEnum {
    /// The script ended by itself.
    Ended { exit_code: i32 },
    /// The script was stopped at its time limit.
    TimeLimitReached { limit: Duration },
    /// The sandbox stopped under the script.
    SandboxLost,
}

/// One script's result.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptResultValueObject {
    pub ending: ScriptEndingEnum,
    pub printed: PrintedOutputValueObject,
    pub error_tail: ErrorTailValueObject,
}

impl ScriptResultValueObject {
    /// Only a script that ended by itself with code 0 succeeded, whatever it printed.
    #[must_use]
    pub const fn is_success(&self) -> bool {
        matches!(self.ending, ScriptEndingEnum::Ended { exit_code: 0 })
    }
}

#[cfg(test)]
#[path = "script_result_value_object_test.rs"]
mod script_result_value_object_test;
