use std::time::Duration;

use super::{LimitsResponse, limits_from};

#[test]
fn limits_keep_their_values() {
    let limits = limits_from(&LimitsResponse {
        timeout_seconds: 5,
        max_timeout_seconds: 60,
        result_bytes: 1024,
    });

    assert_eq!(limits.time_limit, Duration::from_secs(5));
    assert_eq!(limits.max_time_limit, Duration::from_mins(1));
    assert_eq!(limits.result_bytes, 1024);
}
