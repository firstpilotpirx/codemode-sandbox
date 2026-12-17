use std::time::Duration;

use super::ScriptEndingEnum;
use crate::core::mod_test::ended_with;

#[test]
fn only_exit_code_zero_is_a_success() {
    assert!(ended_with(ScriptEndingEnum::Ended { exit_code: 0 }).is_success());
    for ending in [
        ScriptEndingEnum::Ended { exit_code: 1 },
        ScriptEndingEnum::Ended { exit_code: -9 },
        ScriptEndingEnum::TimeLimitReached {
            limit: Duration::ZERO,
        },
        ScriptEndingEnum::SandboxLost,
    ] {
        assert!(!ended_with(ending).is_success(), "{ending:?}");
    }
}
