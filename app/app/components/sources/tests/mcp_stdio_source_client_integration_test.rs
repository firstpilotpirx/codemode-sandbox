//! The MCP client against a real source process, through the component's entry.

mod support;

use std::{process::Command, time::Duration};

use serde_json::{Value, json};
use sources::{FunctionCallErrorKindEnum, SourcesGateway};

use support::{TestSources, source_entry, test_source};

const TIME_LEFT: Duration = Duration::from_secs(60);
const MIB: u64 = 1024 * 1024;

async fn call(gateway: &SourcesGateway, id: &str, arguments: Value) -> anyhow::Result<Value> {
    let answer = gateway
        .call_function(id, &arguments.to_string(), TIME_LEFT)
        .await?;
    Ok(serde_json::from_str(&answer)?)
}

fn github(more: &str) -> anyhow::Result<TestSources> {
    TestSources::new(&source_entry("github", &test_source()?, more), &[])
}

fn is_running(process: &Value) -> bool {
    Command::new("kill")
        .args(["-0", &process.to_string()])
        .output()
        .is_ok_and(|output| output.status.success())
}

async fn both_end(processes: &Value) -> bool {
    for _ in 0..50 {
        if !is_running(&processes["own"]) && !is_running(&processes["child"]) {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    false
}

#[tokio::test]
async fn a_source_lists_every_function_also_one_without_a_schema() {
    let sources = github("").unwrap();

    let list = sources.gateway.list_functions().await.unwrap();

    assert_eq!(list.connected, ["github"]);
    let find = |id: &str| list.functions.iter().find(|function| function.id == id);
    let search = find("github.search_issues").expect("the source offers it");
    assert_eq!(search.source, "github");
    assert_eq!(search.description, "Search issues in repositories");
    assert!(
        search
            .input_schema
            .as_ref()
            .is_some_and(|schema| schema.contains("\"query\""))
    );
    let bare = find("github.no_schema").expect("one difficult function hides no other");
    assert_eq!(bare.input_schema, None);
    assert!(find("github.get_issue_2").is_some());
}

#[tokio::test]
async fn an_answer_comes_in_the_form_the_source_gave_it() {
    let sources = github("").unwrap();
    let gateway = &sources.gateway;

    let structured = call(gateway, "github.page", json!({ "page-size": 5 }))
        .await
        .unwrap();
    let text = call(gateway, "github.echo", json!({ "text": "123" }))
        .await
        .unwrap();
    let renamed = call(gateway, "github.get_issue_2", json!({ "number": 18 }))
        .await
        .unwrap();
    let huge = call(gateway, "github.huge", json!({ "bytes": 16 * MIB }))
        .await
        .unwrap();

    assert_eq!(structured, json!({ "page-size": 5 }));
    assert_eq!(text, json!("123"));
    assert_eq!(renamed["state"], "closed");
    assert_eq!(
        huge.as_str().map(str::len),
        Some(usize::try_from(16 * MIB).unwrap())
    );
}

#[tokio::test]
async fn a_call_that_cannot_work_names_its_reason() {
    let sources = github("").unwrap();
    let kind = async |id: &str, arguments: &str| {
        let error = sources
            .gateway
            .call_function(id, arguments, TIME_LEFT)
            .await
            .unwrap_err();
        (error.kind, error.message)
    };

    let (refused, text) = kind("github.fail", r#"{"message":"no such issue"}"#).await;
    let (unknown, _) = kind("github.close_issue", "{}").await;
    let (arguments, _) = kind("github.echo", "[1]").await;

    assert_eq!(
        (refused, text.as_str()),
        (FunctionCallErrorKindEnum::SourceError, "no such issue")
    );
    assert_eq!(unknown, FunctionCallErrorKindEnum::UnknownFunction);
    assert_eq!(arguments, FunctionCallErrorKindEnum::InvalidArguments);
}

#[tokio::test]
async fn slow_calls_do_not_wait_for_each_other() {
    let sources = github("").unwrap();
    sources.gateway.list_functions().await.unwrap();
    let started = tokio::time::Instant::now();

    let slow = || call(&sources.gateway, "github.slow", json!({ "seconds": 2 }));
    let (first, second, third) = tokio::join!(slow(), slow(), slow());

    assert_eq!(
        (first.unwrap(), second.unwrap(), third.unwrap()),
        (json!("done"), json!("done"), json!("done"))
    );
    assert!(
        started.elapsed() < Duration::from_secs(5),
        "{:?}",
        started.elapsed()
    );
}

#[tokio::test]
async fn a_source_gets_only_the_variables_meant_for_it() {
    let more = "env = { GITHUB_HOST = \"example\" }\nenv_from = { GITHUB_TOKEN = \"MY_TOKEN\" }";
    let settings = source_entry("github", &test_source().unwrap(), more);
    let variables = [
        ("HOME", "/nowhere"),
        ("LANG", "C"),
        ("MY_TOKEN", "test-key"),
        ("OTHER_TOKEN", "not-for-it"),
    ];
    let sources = TestSources::new(&settings, &variables).unwrap();

    let arguments = json!({ "name": "GITHUB_TOKEN", "value": "test-key" });
    let seen = call(&sources.gateway, "github.environment", arguments)
        .await
        .unwrap();

    let mut names: Vec<&str> = seen["names"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .filter(|name| !name.starts_with("__"))
        .collect();
    names.sort_unstable();
    assert_eq!(
        names,
        ["GITHUB_HOST", "GITHUB_TOKEN", "HOME", "LANG", "PATH"]
    );
    assert_eq!(seen["holds_value"], true);
}

#[tokio::test]
async fn a_source_that_cannot_start_says_why() {
    let settings = [
        source_entry("missing", "jira-mcp".as_ref(), ""),
        source_entry("ends", "/usr/bin/false".as_ref(), ""),
        source_entry("silent", "/bin/cat".as_ref(), "call_timeout_seconds = 1"),
        source_entry(
            "keyless",
            "/bin/cat".as_ref(),
            "env_from = { JIRA_TOKEN = \"hidden-name\" }",
        ),
    ];
    let sources = TestSources::new(&settings.concat(), &[]).unwrap();

    let list = sources.gateway.list_functions().await.unwrap();

    let reason = |source: &str| {
        let missing = list
            .unavailable
            .iter()
            .find(|missing| missing.source == source);
        missing
            .map(|missing| missing.reason.clone())
            .unwrap_or_default()
    };
    assert_eq!(reason("missing"), "command not found: jira-mcp");
    assert!(
        reason("ends").starts_with("it ended at its start"),
        "{}",
        reason("ends")
    );
    assert_eq!(reason("silent"), "it did not answer within 1 second");
    assert!(
        reason("keyless").contains("`JIRA_TOKEN`"),
        "{}",
        reason("keyless")
    );
    assert!(
        !reason("keyless").contains("hidden"),
        "{}",
        reason("keyless")
    );
}

#[tokio::test]
async fn closing_ends_the_source_and_its_children_and_starts_none_again() {
    let sources = github("").unwrap();
    let processes = call(&sources.gateway, "github.processes", json!({}))
        .await
        .unwrap();
    assert!(is_running(&processes["own"]) && is_running(&processes["child"]));

    sources.gateway.close().await;

    assert!(both_end(&processes).await, "{processes}");
    let after = sources.gateway.list_functions().await.unwrap();
    assert_eq!(after.connected, Vec::<String>::new());
}

#[tokio::test]
async fn closing_does_not_wait_for_a_source_that_starts_slowly() {
    let sources = TestSources::new(&source_entry("quiet", "/bin/sleep".as_ref(), ""), &[]).unwrap();
    let quiet = "[[sources]]\nname = \"quiet\"\ncommand = [\"/bin/sleep\", \"60\"]\n";
    sources.write_settings(quiet).unwrap();
    let gateway = sources.gateway.clone();
    let listing = tokio::spawn(async move { gateway.list_functions().await });
    tokio::time::sleep(Duration::from_millis(300)).await;

    let closed = tokio::time::timeout(Duration::from_secs(10), sources.gateway.close()).await;

    assert!(closed.is_ok());
    let list = tokio::time::timeout(Duration::from_secs(10), listing)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert_eq!(list.unavailable.len(), 1);
}

#[tokio::test]
async fn a_changed_source_starts_anew_and_a_removed_one_ends() {
    let sources = github("").unwrap();
    let first = call(&sources.gateway, "github.processes", json!({}))
        .await
        .unwrap();
    let unchanged = call(&sources.gateway, "github.processes", json!({}))
        .await
        .unwrap();

    sources
        .write_settings(&source_entry(
            "github",
            &test_source().unwrap(),
            "call_timeout_seconds = 9",
        ))
        .unwrap();
    let second = call(&sources.gateway, "github.processes", json!({}))
        .await
        .unwrap();
    let first_ended = both_end(&first).await;
    sources.write_settings("").unwrap();
    let list = sources.gateway.list_functions().await.unwrap();

    assert_eq!(first["own"], unchanged["own"]);
    assert_ne!(first["own"], second["own"]);
    assert!(first_ended, "{first}");
    assert_eq!(list.connected, Vec::<String>::new());
    assert!(both_end(&second).await, "{second}");
}
