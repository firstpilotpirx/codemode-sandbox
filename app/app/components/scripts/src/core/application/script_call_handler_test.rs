use std::sync::Arc;
use std::time::Duration;

use super::ScriptCallHandler;
use crate::core::application::call_handler_service::CallHandlerService;
use crate::core::application::mod_test::{FakeHost, call, run_now};
use crate::core::domain::function_call_value_object::CallErrorKindEnum;

const LIMIT: Duration = Duration::from_secs(10);

fn handler(host: &Arc<FakeHost>) -> ScriptCallHandler {
    ScriptCallHandler::new(host.clone(), host.clone(), LIMIT)
}

#[test]
fn a_call_is_passed_on_with_the_time_the_script_has_left() {
    let host = Arc::new(FakeHost::default());
    let handler = handler(&host);
    host.pass_time(Duration::from_secs(4));

    assert_eq!(run_now(handler.handle(call())), Ok("[]".to_owned()));
    assert_eq!(
        host.events(),
        ["call github.list_issues {} with 5500ms left"]
    );
}

#[test]
fn a_call_after_the_deadline_is_refused_by_name() {
    let host = Arc::new(FakeHost::default());
    let handler = handler(&host);
    host.pass_time(LIMIT);

    let error = run_now(handler.handle(call())).unwrap_err();
    assert_eq!(error.kind, CallErrorKindEnum::NoAnswer);
    assert_eq!(error.function, "github.list_issues");
    assert_eq!(host.events(), Vec::<String>::new());
}
