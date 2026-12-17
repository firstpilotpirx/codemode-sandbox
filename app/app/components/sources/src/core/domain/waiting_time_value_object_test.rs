use std::time::Duration;

use super::WaitingTimeValueObject;

const CALL_TIMEOUT: Duration = Duration::from_secs(30);

#[test]
fn with_much_time_left_the_source_gets_its_own_waiting_time() {
    let waiting = WaitingTimeValueObject::for_call(CALL_TIMEOUT, Duration::from_secs(120));

    assert_eq!(waiting.duration(), CALL_TIMEOUT);
}

#[test]
fn the_error_comes_before_the_end_of_the_script() {
    let left = Duration::from_secs(10);

    let waiting = WaitingTimeValueObject::for_call(CALL_TIMEOUT, left);

    assert_eq!(waiting.duration(), Duration::from_millis(9_500));
}

#[test]
fn with_almost_no_time_left_half_of_it_is_waited() {
    let waiting = WaitingTimeValueObject::for_call(CALL_TIMEOUT, Duration::from_millis(400));

    assert_eq!(waiting.duration(), Duration::from_millis(200));
}

#[test]
fn the_text_is_short() {
    let text = |millis| WaitingTimeValueObject(Duration::from_millis(millis)).to_string();

    assert_eq!(text(30_000), "30 seconds");
    assert_eq!(text(1_000), "1 second");
    assert_eq!(text(9_500), "9.5 seconds");
    assert_eq!(text(9_460), "9.4 seconds");
}
