//! The limits of the settings.

use std::time::Duration;

/// The agent asked for more time than the settings allow.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the time limit of {} seconds is above the maximum of {} seconds", asked.as_secs(), maximum.as_secs())]
pub struct TimeLimitTooLongError {
    pub asked: Duration,
    pub maximum: Duration,
}

/// What the settings allow a script.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LimitsValueObject {
    pub time_limit: Duration,
    pub max_time_limit: Duration,
    pub result_bytes: usize,
}

impl LimitsValueObject {
    /// The time limit of a script: what the agent asked for, else the settings' own.
    ///
    /// # Errors
    /// The agent asked for more than the maximum.
    pub fn time_limit_for(
        &self,
        asked: Option<Duration>,
    ) -> Result<Duration, TimeLimitTooLongError> {
        asked.map_or(Ok(self.time_limit), |asked| self.allowed(asked))
    }

    fn allowed(&self, asked: Duration) -> Result<Duration, TimeLimitTooLongError> {
        let maximum = self.max_time_limit;
        if asked > maximum {
            return Err(TimeLimitTooLongError { asked, maximum });
        }
        Ok(asked)
    }
}

#[cfg(test)]
#[path = "limits_value_object_test.rs"]
mod limits_value_object_test;
