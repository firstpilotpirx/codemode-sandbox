//! The port to the time, over the system's clock that never goes back.

use std::time::Duration;

use tokio::time::Instant;

use crate::core::application::clock_service::ClockService;

/// Counts from its own creation.
#[derive(Debug, Clone, Copy)]
pub struct SystemClockService {
    start: Instant,
}

impl SystemClockService {
    #[must_use]
    pub fn new() -> Self {
        Self {
            start: Instant::now(),
        }
    }
}

impl Default for SystemClockService {
    fn default() -> Self {
        Self::new()
    }
}

impl ClockService for SystemClockService {
    fn now(&self) -> Duration {
        self.start.elapsed()
    }
}

#[cfg(test)]
#[path = "system_clock_service_test.rs"]
mod system_clock_service_test;
