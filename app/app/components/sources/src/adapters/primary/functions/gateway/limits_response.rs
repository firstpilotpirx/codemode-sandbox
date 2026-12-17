use crate::core::domain::limits_value_object::LimitsValueObject;

/// The limits of a script, as the settings give them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LimitsResponse {
    /// The time limit of a script that asks for none.
    pub timeout_seconds: u64,
    /// The highest time limit a script may ask for.
    pub max_timeout_seconds: u64,
    /// How much of a script's output is kept.
    pub result_bytes: u64,
}

impl From<LimitsValueObject> for LimitsResponse {
    fn from(limits: LimitsValueObject) -> Self {
        Self {
            timeout_seconds: limits.timeout_seconds,
            max_timeout_seconds: limits.max_timeout_seconds,
            result_bytes: limits.result_bytes,
        }
    }
}

#[cfg(test)]
#[path = "limits_response_test.rs"]
mod limits_response_test;
