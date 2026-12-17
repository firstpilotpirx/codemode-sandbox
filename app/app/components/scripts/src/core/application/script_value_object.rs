//! The script the agent sent.

use std::time::Duration;

const TEST_TIME_LIMIT: Duration = Duration::from_secs(30);
const TEST_RESULT_BYTES: usize = 1024;

/// A script and the limits it runs under.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScriptValueObject {
    pub code: String,
    /// Counted from the start of the script, not of the sandbox.
    pub time_limit: Duration,
    /// The bytes of its output that are kept.
    pub result_bytes: usize,
}

impl ScriptValueObject {
    /// The one line that proves a sandbox runs Python.
    #[must_use]
    pub fn test_script() -> Self {
        Self {
            code: "print(\"ready\")".to_owned(),
            time_limit: TEST_TIME_LIMIT,
            result_bytes: TEST_RESULT_BYTES,
        }
    }
}

#[cfg(test)]
#[path = "script_value_object_test.rs"]
mod script_value_object_test;
