use super::LimitsValueObject;

#[test]
fn limits_the_settings_leave_out_are_the_usual_ones() {
    let limits = LimitsValueObject::from_settings(None, None, None).unwrap();

    assert_eq!(limits, LimitsValueObject::default());
    assert_eq!(limits.timeout_seconds, 120);
    assert_eq!(limits.max_timeout_seconds, 600);
    assert_eq!(limits.result_bytes, 65_536);
}

#[test]
fn a_low_maximum_lowers_the_usual_time_limit() {
    let limits = LimitsValueObject::from_settings(None, Some(60), None).unwrap();

    assert_eq!(limits.timeout_seconds, 60);
}

#[test]
fn a_time_limit_above_the_maximum_is_refused() {
    let error = LimitsValueObject::from_settings(Some(900), None, None).unwrap_err();

    assert_eq!(
        error.to_string(),
        "`timeout_seconds` is more than `max_timeout_seconds`, which is 600"
    );
}
