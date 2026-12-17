//! The port to the time.

use std::time::Duration;

/// A clock that only goes forward.
pub trait ClockService: Send + Sync {
    /// The time since some fixed moment.
    fn now(&self) -> Duration;
}
