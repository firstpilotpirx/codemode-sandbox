use std::{fmt, time::Duration};

const MARGIN: Duration = Duration::from_millis(500);
const MILLIS_IN_TENTH: u32 = 100;

/// How long the program waits for a source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct WaitingTimeValueObject(Duration);

impl WaitingTimeValueObject {
    pub(crate) fn for_start(call_timeout: Duration) -> Self {
        Self(call_timeout)
    }

    /// The source's own waiting time, cut so that the script still gets the error before its limit.
    pub(crate) fn for_call(call_timeout: Duration, time_left: Duration) -> Self {
        let margin = MARGIN.min(time_left / 2);
        Self(call_timeout.min(time_left.saturating_sub(margin)))
    }

    pub(crate) fn duration(self) -> Duration {
        self.0
    }
}

impl fmt::Display for WaitingTimeValueObject {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let seconds = self.0.as_secs();
        let tenths = self.0.subsec_millis() / MILLIS_IN_TENTH;
        match (seconds, tenths) {
            (1, 0) => formatter.write_str("1 second"),
            (_, 0) => write!(formatter, "{seconds} seconds"),
            _ => write!(formatter, "{seconds}.{tenths} seconds"),
        }
    }
}

#[cfg(test)]
#[path = "waiting_time_value_object_test.rs"]
mod waiting_time_value_object_test;
