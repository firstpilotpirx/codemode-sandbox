use std::sync::Arc;

use super::{PreparationOutcomeEnum, PrepareRuntimeError, PrepareRuntimeUseCase};
use crate::core::application::mod_test::{FakeHost, run_now};
use crate::core::application::port_errors::{RuntimeFilesError, SandboxError};
use crate::core::domain::script_result_value_object::ScriptEndingEnum;

type Outcome = Result<PreparationOutcomeEnum, PrepareRuntimeError>;

fn prepare(host: FakeHost) -> (Outcome, Vec<String>) {
    let host = Arc::new(host);
    let use_case = PrepareRuntimeUseCase::new(host.clone(), host.clone(), host.clone());
    (run_now(use_case.execute()), host.events())
}

fn unprepared() -> FakeHost {
    FakeHost {
        is_ready: false,
        ..Default::default()
    }
}

#[test]
fn the_steps_are_done_in_order_and_recorded_last() {
    let (outcome, events) = prepare(unprepared());

    assert_eq!(outcome, Ok(PreparationOutcomeEnum::Prepared));
    assert_eq!(
        events,
        [
            "VmRuntime started",
            "VmRuntime fetched 1 of Some(2)",
            "VmRuntime succeeded: Some(\"microsandbox 0.8.5\")",
            "PythonImage started",
            "PythonImage fetched 1 of None",
            "create for 30s",
            "PythonImage succeeded: Some(\"Python 3.14.11\")",
            "TestScript started",
            "run print(\"ready\")",
            "destroy 1",
            "mark ready",
            "TestScript succeeded: None",
        ]
    );
}

#[test]
fn preparing_again_does_nothing() {
    let (outcome, events) = prepare(FakeHost::default());
    assert_eq!(outcome, Ok(PreparationOutcomeEnum::AlreadyReady));
    assert_eq!(events, Vec::<String>::new());
}

#[test]
fn an_unknown_file_stops_the_preparation() {
    let error = RuntimeFilesError::UnknownFile {
        file: "runtime.tar.gz".to_owned(),
        expected: "5dc0".to_owned(),
        got: "91be".to_owned(),
    };
    let (outcome, events) = prepare(FakeHost {
        install: Err(error.clone()),
        ..unprepared()
    });

    assert_eq!(outcome, Err(PrepareRuntimeError::RuntimeFiles(error)));
    assert_eq!(events.last().unwrap(), "VmRuntime failed");
}

#[test]
fn an_image_that_cannot_be_fetched_stops_the_preparation() {
    let error = SandboxError::Unusable("no network".to_owned());
    let (outcome, events) = prepare(FakeHost {
        create: Err(error.clone()),
        ..unprepared()
    });

    assert_eq!(outcome, Err(PrepareRuntimeError::Sandbox(error)));
    assert_eq!(events.last().unwrap(), "PythonImage failed");
}

#[test]
fn a_test_script_that_fails_leaves_no_sandbox_and_no_record() {
    let endings = [
        Ok(ScriptEndingEnum::Ended { exit_code: 1 }),
        Err(SandboxError::Unusable("gone".to_owned())),
    ];
    for run in endings {
        let (outcome, events) = prepare(FakeHost {
            run,
            ..unprepared()
        });

        assert!(outcome.is_err());
        assert!(events.ends_with(&["destroy 1".to_owned(), "TestScript failed".to_owned()]));
    }
}
