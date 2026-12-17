//! The MCP server with a real MCP client; only what lies behind the use cases is a fake.

mod support;

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use scripts::{
    CallError, FunctionCallValueObject, FunctionCatalogValueObject, FunctionsService,
    LimitsValueObject, SettingsError,
};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, duplex, split};
use tokio::time::{sleep, timeout};

use support::{FakeHost, FakeScript, TestAgent, ToolAnswer, locked};

const SOON: Duration = Duration::from_secs(4);
const A_MOMENT: Duration = Duration::from_millis(20);
const CLEAN_END: [&str; 5] = [
    "remove left over",
    "create",
    "run",
    "close sandboxes",
    "destroy",
];

/// Settings that name no source.
struct NoFunctions;

#[async_trait]
impl FunctionsService for NoFunctions {
    async fn read_limits(&self) -> Result<LimitsValueObject, SettingsError> {
        Ok(LimitsValueObject {
            time_limit: Duration::from_mins(2),
            max_time_limit: Duration::from_mins(10),
            result_bytes: 1024,
        })
    }

    async fn list(&self) -> Result<FunctionCatalogValueObject, SettingsError> {
        Ok(FunctionCatalogValueObject::default())
    }

    async fn call(
        &self,
        call: &FunctionCallValueObject,
        _time_left: Duration,
    ) -> Result<String, CallError> {
        Ok(call.arguments.clone())
    }
}

fn host_with(script: FakeScript) -> Arc<FakeHost> {
    let host = FakeHost::that_is_ready();
    *locked(&host.script) = script;
    Arc::new(host)
}

fn endless() -> Arc<FakeHost> {
    host_with(FakeScript {
        never_ends: true,
        ..FakeScript::default()
    })
}

fn some_script() -> Value {
    json!({ "language": "python", "code": "pass" })
}

/// Starts a script, waits until it runs and stops waiting for its answer.
async fn leave_a_script_running(agent: &TestAgent, host: &FakeHost) -> anyhow::Result<()> {
    let until_it_runs = async {
        while !host.events().contains(&"run") {
            sleep(A_MOMENT).await;
        }
    };
    tokio::select! {
        answer = agent.call("run_script", some_script()) => {
            anyhow::bail!("the script already ended: {answer:?}")
        }
        started = timeout(SOON, until_it_runs) => Ok(started?),
    }
}

#[tokio::test]
async fn the_agent_gets_three_tools_and_their_answers() {
    let host = host_with(FakeScript {
        calls: vec![("github.echo", "{\"a\":1}")],
        prints: "17\n".to_owned(),
        ..FakeScript::default()
    });
    let agent = TestAgent::connect(Arc::new(NoFunctions), host)
        .await
        .unwrap();

    let tools = agent.client.list_all_tools().await.unwrap();
    let names: Vec<_> = tools.iter().map(|tool| tool.name.as_ref()).collect();
    assert_eq!(
        names,
        ["search_functions", "describe_functions", "run_script"]
    );

    let answer = agent.call("run_script", some_script()).await.unwrap();
    let expected = ToolAnswer {
        is_failure: false,
        texts: vec!["{\"a\":1}\n17\n".to_owned()],
    };
    assert_eq!(answer, expected);
}

#[tokio::test]
async fn an_unknown_tool_and_wrong_arguments_are_refused() {
    let agent = TestAgent::connect(Arc::new(NoFunctions), endless())
        .await
        .unwrap();

    let unknown = agent.call("sing", json!({})).await;
    let wrong = agent
        .call("search_functions", json!({ "words": "x" }))
        .await
        .unwrap();

    let error = unknown.unwrap_err();
    assert!(error.to_string().contains("unknown tool: sing"), "{error}");
    assert!(wrong.is_failure, "{wrong:?}");
    assert!(
        wrong.texts[0].contains("unknown field `words`"),
        "{wrong:?}"
    );
}

#[tokio::test]
async fn the_output_holds_only_the_protocol() {
    let (agent_side, server_side) = duplex(64 * 1024);
    let (input, output) = split(server_side);
    let server =
        support::test_agent::agent_server(Arc::new(NoFunctions), host_with(FakeScript::default()));
    let serving = tokio::spawn(server.serve(input, output, std::future::pending()));
    let (from_server, mut to_server) = split(agent_side);
    let requests = [
        json!({ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {
            "protocolVersion": "2025-06-18", "capabilities": {},
            "clientInfo": { "name": "test", "version": "1" } } }),
        json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }),
        json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {
            "name": "run_script", "arguments": some_script() } }),
    ];

    for request in requests {
        to_server
            .write_all(format!("{request}\n").as_bytes())
            .await
            .unwrap();
    }
    let mut lines = BufReader::new(from_server).lines();
    let mut answers = Vec::new();
    while answers.len() < 2 {
        let line = timeout(SOON, lines.next_line()).await.unwrap().unwrap();
        answers.push(serde_json::from_str::<Value>(&line.unwrap()).unwrap());
    }
    to_server.shutdown().await.unwrap();
    timeout(SOON, serving).await.unwrap().unwrap().unwrap();

    let rest = lines.next_line().await.unwrap();
    assert!(rest.is_none(), "{rest:?}");
    let ids: Vec<_> = answers.iter().map(|answer| &answer["id"]).collect();
    assert_eq!(ids, [&json!(1), &json!(2)]);
    assert!(answers.iter().all(|answer| answer["jsonrpc"] == "2.0"));
}

#[tokio::test]
async fn a_closed_input_ends_the_running_script_and_the_server() {
    let host = endless();
    let agent = TestAgent::connect(Arc::new(NoFunctions), host.clone())
        .await
        .unwrap();
    leave_a_script_running(&agent, &host).await.unwrap();
    assert!(!host.events().contains(&"destroy"), "nobody waits for it");

    agent.client.cancel().await.unwrap();
    timeout(SOON, agent.serving)
        .await
        .unwrap()
        .unwrap()
        .unwrap();

    assert_eq!(host.events(), CLEAN_END);
}

#[tokio::test]
async fn an_ask_to_end_ends_the_running_script_and_the_server() {
    let host = endless();
    let agent = TestAgent::connect(Arc::new(NoFunctions), host.clone())
        .await
        .unwrap();
    leave_a_script_running(&agent, &host).await.unwrap();

    agent.close().await.unwrap();

    assert_eq!(host.events(), CLEAN_END);
}
