use std::time::Duration;

use super::super::mod_test::texts;
use super::{not_run_answer, script_answer};
use crate::core::application::port_errors::{SandboxError, SettingsError};
use crate::core::application::run_script_use_case::RunScriptError;
use crate::core::domain::error_tail_value_object::ErrorTailValueObject;
use crate::core::domain::limits_value_object::TimeLimitTooLongError;
use crate::core::domain::printed_output_value_object::PrintedOutputValueObject;
use crate::core::domain::script_result_value_object::{ScriptEndingEnum, ScriptResultValueObject};

const LIMIT: usize = 8;

fn result(ending: ScriptEndingEnum, printed: &str, errors: &str) -> ScriptResultValueObject {
    let mut output = PrintedOutputValueObject::new(LIMIT);
    output.push(printed.as_bytes());
    let mut error_tail = ErrorTailValueObject::default();
    error_tail.push(errors.as_bytes());
    ScriptResultValueObject {
        ending,
        printed: output,
        error_tail,
    }
}

#[test]
fn success_gives_exactly_what_the_script_printed() {
    let answer = script_answer(&result(
        ScriptEndingEnum::Ended { exit_code: 0 },
        "17\n",
        "",
    ));

    assert_eq!(answer.is_error, Some(false));
    assert_eq!(texts(&answer), ["17\n"]);
}

#[test]
fn success_without_output_says_so() {
    let answer = script_answer(&result(
        ScriptEndingEnum::Ended { exit_code: 0 },
        "",
        "warning",
    ));

    assert_eq!(answer.is_error, Some(false));
    assert_eq!(
        texts(&answer),
        ["[The script ended well and printed nothing.]"]
    );
}

#[test]
fn a_cut_is_told_in_a_part_of_its_own() {
    let answer = script_answer(&result(
        ScriptEndingEnum::Ended { exit_code: 0 },
        "0123456789",
        "",
    ));

    assert_eq!(answer.is_error, Some(false));
    assert_eq!(
        texts(&answer),
        [
            "01234567",
            "[Cut: the script printed 10 bytes, the limit is 8. Print less.]"
        ]
    );
}

#[test]
fn a_failure_holds_the_code_the_error_and_what_was_printed() {
    let answer = script_answer(&result(
        ScriptEndingEnum::Ended { exit_code: 1 },
        "page 1\n",
        "NameError: no name\n",
    ));

    assert_eq!(answer.is_error, Some(true));
    assert_eq!(
        texts(&answer),
        [
            "The script failed (exit code 1).\nNameError: no name\nPrinted before the failure:\npage 1"
        ]
    );
}

#[test]
fn a_cut_failure_tells_the_cut_too() {
    let answer = script_answer(&result(
        ScriptEndingEnum::Ended { exit_code: 2 },
        "0123456789",
        "",
    ));

    assert_eq!(answer.is_error, Some(true));
    assert_eq!(
        texts(&answer),
        [
            "The script failed (exit code 2).\nPrinted before the failure:\n01234567",
            "[Cut: the script printed 10 bytes, the limit is 8. Print less.]"
        ]
    );
}

#[test]
fn the_time_limit_and_a_lost_sandbox_are_failures_of_their_own() {
    let limit = Duration::from_secs(120);
    let stopped = script_answer(&result(
        ScriptEndingEnum::TimeLimitReached { limit },
        "",
        "",
    ));
    let lost = script_answer(&result(ScriptEndingEnum::SandboxLost, "", ""));

    assert_eq!((stopped.is_error, lost.is_error), (Some(true), Some(true)));
    assert_eq!(
        texts(&stopped),
        ["The script was stopped: it ran longer than its limit of 120 seconds."]
    );
    assert_eq!(
        texts(&lost),
        [
            "The sandbox was lost while the script ran. This is not a mistake in the script; run it again."
        ]
    );
}

#[test]
fn a_script_that_did_not_run_is_a_failure_with_the_reason() {
    let too_long = TimeLimitTooLongError {
        asked: Duration::from_hours(1),
        maximum: Duration::from_mins(10),
    };
    let cases = [
        (
            RunScriptError::NotPrepared,
            "The files for running scripts are missing. Ask the user to run: codemode-sandbox setup",
        ),
        (
            RunScriptError::TimeLimitTooLong(too_long),
            "The script did not run: the time limit of 3600 seconds is above the maximum of 600 seconds",
        ),
        (
            RunScriptError::Settings(SettingsError("settings.toml, line 2: wrong".to_owned())),
            "The script did not run: settings.toml, line 2: wrong",
        ),
        (
            RunScriptError::Sandbox(SandboxError::Closed),
            "The script did not run: the program is ending and runs no new script",
        ),
    ];

    for (error, text) in cases {
        let answer = not_run_answer(&error);

        assert_eq!(answer.is_error, Some(true));
        assert_eq!(texts(&answer), [text]);
    }
}
