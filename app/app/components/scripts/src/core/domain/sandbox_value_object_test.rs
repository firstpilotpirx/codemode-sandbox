use std::time::Duration;

use super::{SandboxSpecValueObject, SandboxValueObject};

#[test]
fn a_sandbox_outlives_its_script_by_half_a_minute() {
    let spec = SandboxSpecValueObject {
        time_limit: Duration::from_secs(120),
    };
    assert_eq!(spec.max_duration(), Duration::from_secs(150));
}

#[test]
fn a_sandbox_is_named_after_its_slot() {
    let sandbox = SandboxValueObject {
        slot: 3,
        socket_path: "run/3/s".to_owned(),
    };
    assert_eq!(sandbox.name(), "cms-3");
}
