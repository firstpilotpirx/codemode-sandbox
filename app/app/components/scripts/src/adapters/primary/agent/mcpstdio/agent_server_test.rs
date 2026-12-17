use std::future::{pending, ready};
use std::sync::Arc;

use tokio::io::{empty, sink};

use super::{
    AgentServer, CleanUpSandboxesUseCase, DescribeFunctionsUseCase, RunScriptUseCase,
    SearchFunctionsUseCase,
};
use crate::core::application::mod_test::FakeHost;

fn server(host: &Arc<FakeHost>) -> AgentServer {
    AgentServer::new(
        SearchFunctionsUseCase::new(host.clone()),
        DescribeFunctionsUseCase::new(host.clone()),
        RunScriptUseCase::new(
            host.clone(),
            host.clone(),
            host.clone(),
            host.clone(),
            host.clone(),
        ),
        CleanUpSandboxesUseCase::new(host.clone()),
        "settings.toml",
    )
}

#[tokio::test]
async fn an_agent_that_never_speaks_still_leaves_no_sandbox() {
    let host = Arc::new(FakeHost::default());

    let outcome = server(&host).serve(empty(), sink(), pending()).await;

    assert_eq!(outcome, Ok(()));
    assert_eq!(host.events(), ["remove left over", "close sandboxes"]);
}

#[tokio::test]
async fn ends_when_asked_to_before_the_agent_spoke() {
    let host = Arc::new(FakeHost::default());
    let (_agent, input) = tokio::io::duplex(1);

    let outcome = server(&host).serve(input, sink(), ready(())).await;

    assert_eq!(outcome, Ok(()));
    assert_eq!(host.events(), ["remove left over", "close sandboxes"]);
}

#[tokio::test]
async fn another_protocol_is_an_error() {
    let host = Arc::new(FakeHost::default());
    let answer = &b"{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{}}\n"[..];
    let (mut agent, input) = tokio::io::duplex(1024);
    tokio::io::AsyncWriteExt::write_all(&mut agent, answer)
        .await
        .unwrap();

    let outcome = server(&host).serve(input, sink(), pending()).await;

    let error = outcome.unwrap_err().to_string();
    assert!(
        error.starts_with("the agent could not be served: "),
        "{error}"
    );
    assert_eq!(host.events(), ["remove left over", "close sandboxes"]);
}
