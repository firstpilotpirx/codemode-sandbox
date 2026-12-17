use super::{LimitsResponse, LimitsValueObject};

#[test]
fn every_limit_keeps_its_place() {
    let limits = LimitsValueObject::from_settings(Some(1), Some(2), Some(3)).unwrap();

    assert_eq!(
        LimitsResponse::from(limits),
        LimitsResponse {
            timeout_seconds: 1,
            max_timeout_seconds: 2,
            result_bytes: 3
        }
    );
}
