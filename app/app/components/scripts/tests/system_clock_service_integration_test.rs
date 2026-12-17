//! The clock against real waiting.

use std::time::Duration;

use scripts::{ClockService, SystemClockService};

const WAIT: Duration = Duration::from_millis(50);

#[tokio::test]
async fn the_clock_counts_the_time_that_passed() {
    let clock = SystemClockService::new();
    let start = clock.now();

    tokio::time::sleep(WAIT).await;

    assert!(clock.now() >= start + WAIT);
}
