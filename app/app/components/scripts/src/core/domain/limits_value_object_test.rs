use std::time::Duration;

use super::LimitsValueObject;

const LIMITS: LimitsValueObject = LimitsValueObject {
    time_limit: Duration::from_secs(120),
    max_time_limit: Duration::from_mins(10),
    result_bytes: 65_536,
};

#[test]
fn without_a_wish_the_settings_decide() {
    assert_eq!(LIMITS.time_limit_for(None), Ok(Duration::from_secs(120)));
}

#[test]
fn a_wish_up_to_the_maximum_is_granted() {
    let maximum = LIMITS.max_time_limit;
    assert_eq!(LIMITS.time_limit_for(Some(maximum)), Ok(maximum));
}

#[test]
fn a_wish_above_the_maximum_is_refused_with_the_maximum() {
    let refusal = LIMITS
        .time_limit_for(Some(Duration::from_hours(1)))
        .unwrap_err();
    assert_eq!(
        refusal.to_string(),
        "the time limit of 3600 seconds is above the maximum of 600 seconds"
    );
}
