const DEFAULT_TIMEOUT_SECONDS: u64 = 120;
const DEFAULT_MAX_TIMEOUT_SECONDS: u64 = 600;
const DEFAULT_RESULT_BYTES: u64 = 65_536;

/// How long a script may run and how much it may print.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct LimitsValueObject {
    pub(crate) timeout_seconds: u64,
    pub(crate) max_timeout_seconds: u64,
    pub(crate) result_bytes: u64,
}

/// A usual time limit above the highest one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("`timeout_seconds` is more than `max_timeout_seconds`, which is {max_timeout_seconds}")]
pub(crate) struct TimeoutAboveMaximumError {
    max_timeout_seconds: u64,
}

impl LimitsValueObject {
    /// The limits the settings name; the program's own for those they leave out.
    pub(crate) fn from_settings(
        timeout_seconds: Option<u64>,
        max_timeout_seconds: Option<u64>,
        result_bytes: Option<u64>,
    ) -> Result<Self, TimeoutAboveMaximumError> {
        let max_timeout_seconds = max_timeout_seconds.unwrap_or(DEFAULT_MAX_TIMEOUT_SECONDS);
        let timeout_seconds =
            timeout_seconds.unwrap_or_else(|| DEFAULT_TIMEOUT_SECONDS.min(max_timeout_seconds));
        if timeout_seconds > max_timeout_seconds {
            return Err(TimeoutAboveMaximumError {
                max_timeout_seconds,
            });
        }
        Ok(Self {
            timeout_seconds,
            max_timeout_seconds,
            result_bytes: result_bytes.unwrap_or(DEFAULT_RESULT_BYTES),
        })
    }
}

impl Default for LimitsValueObject {
    fn default() -> Self {
        Self {
            timeout_seconds: DEFAULT_TIMEOUT_SECONDS,
            max_timeout_seconds: DEFAULT_MAX_TIMEOUT_SECONDS,
            result_bytes: DEFAULT_RESULT_BYTES,
        }
    }
}

#[cfg(test)]
#[path = "limits_value_object_test.rs"]
mod limits_value_object_test;
