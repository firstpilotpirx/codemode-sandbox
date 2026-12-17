use std::sync::Arc;

use serde_json::{Value, json};
use tokio_util::task::TaskTracker;

use super::super::mod_test::{arguments, texts};
use super::{AgentTool, RunScriptTool, RunScriptUseCase};
use crate::core::application::mod_test::FakeHost;

fn tool(host: &Arc<FakeHost>) -> RunScriptTool {
    let use_case = RunScriptUseCase::new(
        host.clone(),
        host.clone(),
        host.clone(),
        host.clone(),
        host.clone(),
    );
    RunScriptTool {
        use_case: Arc::new(use_case),
        running: TaskTracker::new(),
    }
}

async fn refusal_of(request: Value) -> String {
    let host = Arc::new(FakeHost::default());
    let refusal = tool(&host).call(arguments(request)).await.unwrap_err();
    assert!(host.events().is_empty(), "something ran");
    refusal.0
}

#[tokio::test]
async fn runs_the_code_with_the_asked_time_limit() {
    let host = Arc::new(FakeHost::default());
    let request = json!({ "language": "python", "code": "print(17)", "timeout_seconds": 5 });

    let answer = tool(&host).call(arguments(request)).await.unwrap();

    assert_eq!(texts(&answer), ["17\n"]);
    let events = host.events();
    assert!(events.contains(&"create for 5s".to_owned()), "{events:?}");
    assert!(events.contains(&"run print(17)".to_owned()), "{events:?}");
}

#[tokio::test]
async fn another_language_is_refused() {
    let refusal = refusal_of(json!({ "language": "go", "code": "" })).await;

    assert!(refusal.contains("unknown variant `go`"), "{refusal}");
    assert!(refusal.contains("`python`"), "{refusal}");
}

#[tokio::test]
async fn no_time_at_all_is_refused() {
    let request = json!({ "language": "python", "code": "", "timeout_seconds": 0 });

    let refusal = refusal_of(request).await;

    assert!(refusal.contains("nonzero"), "{refusal}");
}
