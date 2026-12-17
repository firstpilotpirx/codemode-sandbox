//! Unit tests of reading a script's events; the integration test of the service covers real runs.

use std::time::Duration;

use ::microsandbox::ExecEvent;

use super::{ScriptRun, ending_of};
use crate::core::application::script_value_object::ScriptValueObject;
use crate::core::domain::script_result_value_object::ScriptEndingEnum;

#[test]
fn each_stream_is_kept_on_its_own() {
    let script = ScriptValueObject {
        code: String::new(),
        time_limit: Duration::from_secs(1),
        result_bytes: 2,
    };
    let mut run = ScriptRun::new(&script);

    run.keep(&ExecEvent::Stdout("abc".into()));
    run.keep(&ExecEvent::Stderr("trouble".into()));

    assert_eq!(run.printed.text(), "ab");
    assert_eq!(run.printed.total_bytes(), 3);
    assert_eq!(run.error_tail.text(), "trouble");
}

#[test]
fn only_the_exit_ends_a_script() {
    let running = ending_of(&ExecEvent::Started { pid: 1 });
    let ended = ending_of(&ExecEvent::Exited { code: 3 });

    assert_eq!(running, None);
    assert_eq!(ended, Some(Ok(ScriptEndingEnum::Ended { exit_code: 3 })));
}
