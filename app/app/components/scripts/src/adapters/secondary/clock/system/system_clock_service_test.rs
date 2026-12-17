//! Unit tests of the clock.

use super::SystemClockService;
use crate::core::application::clock_service::ClockService;

#[test]
fn the_clock_never_goes_back() {
    let clock = SystemClockService::default();

    let earlier = clock.now();

    assert!(clock.now() >= earlier);
}
