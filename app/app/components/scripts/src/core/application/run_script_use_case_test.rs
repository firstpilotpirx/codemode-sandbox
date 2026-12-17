use std::sync::Arc;
use std::time::Duration;

use super::{RunScriptCommand, RunScriptError, RunScriptUseCase};
use crate::core::application::mod_test::{FakeHost, run_now};
use crate::core::application::port_errors::{ChannelError, SandboxError, SettingsError};
use crate::core::domain::script_result_value_object::{ScriptEndingEnum, ScriptResultValueObject};

type Outcome = Result<ScriptResultValueObject, RunScriptError>;

fn run(host: FakeHost, seconds: Option<u64>) -> (Outcome, Vec<String>) {
    let host = Arc::new(host);
    let use_case = RunScriptUseCase::new(
        host.clone(),
        host.clone(),
        host.clone(),
        host.clone(),
        host.clone(),
    );
    let outcome = run_now(use_case.execute(RunScriptCommand {
        code: "print(17)".to_owned(),
        time_limit: seconds.map(Duration::from_secs),
    }));
    (outcome, host.events())
}

#[test]
fn a_script_runs_in_a_sandbox_that_is_destroyed_after_it() {
    let (outcome, events) = run(FakeHost::default(), Some(10));

    assert!(outcome.unwrap().is_success());
    assert_eq!(
        events,
        [
            "create for 10s",
            "open run/1/s",
            "run print(17)",
            "call github.list_issues {} with 9500ms left",
            "close run/1/s",
            "destroy 1",
        ]
    );
}

#[test]
fn the_sandbox_is_destroyed_after_every_ending() {
    let endings = [
        Ok(ScriptEndingEnum::Ended { exit_code: 1 }),
        Ok(ScriptEndingEnum::TimeLimitReached {
            limit: Duration::from_secs(120),
        }),
        Ok(ScriptEndingEnum::SandboxLost),
        Err(SandboxError::Unusable("gone".to_owned())),
    ];
    for ending in endings {
        let (outcome, events) = run(
            FakeHost {
                run: ending.clone(),
                ..Default::default()
            },
            None,
        );

        assert_eq!(
            outcome.map(|result| result.ending),
            ending.map_err(RunScriptError::Sandbox)
        );
        assert!(events.ends_with(&["close run/1/s".to_owned(), "destroy 1".to_owned()]));
    }
}

#[test]
fn without_a_channel_the_script_does_not_run() {
    let error = ChannelError("no socket".to_owned());
    let (outcome, events) = run(
        FakeHost {
            open: Err(error.clone()),
            ..Default::default()
        },
        None,
    );

    assert_eq!(outcome, Err(RunScriptError::Channel(error)));
    assert_eq!(events, ["create for 120s", "open run/1/s", "destroy 1"]);
}

#[test]
fn without_a_sandbox_there_is_nothing_to_destroy() {
    let (outcome, events) = run(
        FakeHost {
            create: Err(SandboxError::Closed),
            ..Default::default()
        },
        None,
    );

    assert_eq!(outcome, Err(RunScriptError::Sandbox(SandboxError::Closed)));
    assert_eq!(events, ["create for 120s"]);
}

#[test]
fn more_time_than_allowed_is_refused_before_anything_starts() {
    let (outcome, events) = run(FakeHost::default(), Some(3600));

    assert!(outcome.unwrap_err().to_string().contains("600 seconds"));
    assert_eq!(events, Vec::<String>::new());
}

#[test]
fn without_the_preparation_nothing_starts() {
    let (outcome, events) = run(
        FakeHost {
            is_ready: false,
            ..Default::default()
        },
        None,
    );

    assert_eq!(outcome, Err(RunScriptError::NotPrepared));
    assert_eq!(events, Vec::<String>::new());
}

#[test]
fn a_mistake_in_the_settings_fails_the_script() {
    let error = SettingsError("line 2: unknown entry".to_owned());
    let (outcome, events) = run(
        FakeHost {
            catalog: Err(error.clone()),
            ..Default::default()
        },
        None,
    );

    assert_eq!(outcome, Err(RunScriptError::Settings(error)));
    assert_eq!(events, Vec::<String>::new());
}
