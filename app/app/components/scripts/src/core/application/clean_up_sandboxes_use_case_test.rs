use std::sync::Arc;

use super::CleanUpSandboxesUseCase;
use crate::core::application::mod_test::{FakeHost, run_now};
use crate::core::application::port_errors::SandboxError;

#[test]
fn the_start_removes_what_was_left() {
    let host = Arc::new(FakeHost::default());
    let outcome = run_now(CleanUpSandboxesUseCase::new(host.clone()).execute_at_start());

    assert_eq!(outcome, Ok(()));
    assert_eq!(host.events(), ["remove left over"]);
}

#[test]
fn a_clean_up_that_fails_says_so() {
    let error = SandboxError::Unusable("busy".to_owned());
    let host = Arc::new(FakeHost {
        create: Err(error.clone()),
        ..Default::default()
    });
    let outcome = run_now(CleanUpSandboxesUseCase::new(host).execute_at_start());

    assert_eq!(outcome, Err(error));
}

#[test]
fn the_end_closes_the_sandboxes() {
    let host = Arc::new(FakeHost::default());
    run_now(CleanUpSandboxesUseCase::new(host.clone()).execute_at_end());

    assert_eq!(host.events(), ["close sandboxes"]);
}
