//! A small MCP server for the tests. It plays a source over standard input and output.
//!
//! It offers 30 issues, 17 of them open, and one function for each kind of trouble a source can make.
//! Started with the argument `many`, it offers 40 functions, as a real source does.

use std::{env, process, sync::Arc};

use serde_json::{Value, json};
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader, stdin, stdout},
    sync::mpsc,
    time::{Duration, sleep},
};

const TOOLS: &str = include_str!("test_source_tools.json");
const MORE_TOOLS: &str = include_str!("test_source_more_tools.json");
const ASKS_FOR_MANY: &str = "many";
const PROTOCOL_VERSION: &str = "2025-06-18";
const ISSUES: u64 = 30;
const OPEN_ISSUES: u64 = 17;
const USUAL_PAGE: u64 = 10;
const CHILD_LIFE_SECONDS: &str = "600";
const METHOD_NOT_FOUND: i64 = -32_601;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let (answers, waiting) = mpsc::unbounded_channel::<Value>();
    let writer = tokio::spawn(write(waiting));

    let tools = Arc::new(tools(env::args().any(|word| word == ASKS_FOR_MANY))?);
    let mut lines = BufReader::new(stdin()).lines();
    while let Some(line) = lines.next_line().await? {
        let request: Value = serde_json::from_str(&line)?;
        if request.get("id").is_some() {
            tokio::spawn(answer(request, tools.clone(), answers.clone()));
        }
    }
    drop(answers);
    writer.await?
}

fn tools(are_many: bool) -> anyhow::Result<Value> {
    let mut tools: Vec<Value> = serde_json::from_str(TOOLS)?;
    if are_many {
        tools.extend(serde_json::from_str::<Vec<Value>>(MORE_TOOLS)?);
    }
    Ok(Value::Array(tools))
}

async fn write(mut waiting: mpsc::UnboundedReceiver<Value>) -> anyhow::Result<()> {
    let mut output = stdout();
    while let Some(answer) = waiting.recv().await {
        output.write_all(format!("{answer}\n").as_bytes()).await?;
        output.flush().await?;
    }
    Ok(())
}

async fn answer(request: Value, tools: Arc<Value>, answers: mpsc::UnboundedSender<Value>) {
    let answer = answer_to(&request, &tools).await;
    if answers.send(answer).is_err() {
        process::exit(1);
    }
}

async fn answer_to(request: &Value, tools: &Value) -> Value {
    let id = &request["id"];
    let result = match request["method"].as_str() {
        Some("initialize") => json!({
            "protocolVersion": PROTOCOL_VERSION,
            "capabilities": { "tools": {} },
            "serverInfo": { "name": "test-source", "version": "1.0.0" }
        }),
        Some("tools/list") => json!({ "tools": tools }),
        Some("tools/call") => {
            call(&request["params"]["name"], &request["params"]["arguments"]).await
        }
        _ => {
            let error = json!({ "code": METHOD_NOT_FOUND, "message": "method not found" });
            return json!({ "jsonrpc": "2.0", "id": id, "error": error });
        }
    };
    json!({ "jsonrpc": "2.0", "id": id, "result": result })
}

async fn call(tool: &Value, arguments: &Value) -> Value {
    match tool.as_str().unwrap_or_default() {
        "search_issues" => search_issues(arguments),
        "list_issues" => structured(&json!({ "issues": page_of_issues(arguments) })),
        "get_issue" | "get-issue" => structured(&issue(arguments["number"].as_u64().unwrap_or(1))),
        "echo" => text(arguments["text"].as_str().unwrap_or_default()),
        "page" => structured(arguments),
        "slow" => {
            sleep(Duration::from_secs(
                arguments["seconds"].as_u64().unwrap_or(1),
            ))
            .await;
            text("done")
        }
        "fail" => refusal(arguments["message"].as_str().unwrap_or("it failed")),
        "huge" => {
            let bytes = arguments["bytes"].as_u64().unwrap_or(1);
            text(&"x".repeat(usize::try_from(bytes).unwrap_or(1)))
        }
        "end" => process::exit(1),
        "environment" => structured(&environment(arguments)),
        "processes" => processes(),
        "tree" | "no_schema" => structured(&json!({ "got": arguments })),
        _ => refusal("unknown tool"),
    }
}

fn text(text: &str) -> Value {
    json!({ "content": [{ "type": "text", "text": text }] })
}

fn structured(value: &Value) -> Value {
    json!({ "content": [{ "type": "text", "text": value.to_string() }], "structuredContent": value })
}

fn refusal(message: &str) -> Value {
    json!({ "content": [{ "type": "text", "text": message }], "isError": true })
}

fn issue(number: u64) -> Value {
    let state = if number <= OPEN_ISSUES {
        "open"
    } else {
        "closed"
    };
    json!({ "number": number, "title": format!("Issue {number}"), "state": state, "body": "long text" })
}

fn page_of_issues(arguments: &Value) -> Vec<Value> {
    let page = arguments["page"].as_u64().unwrap_or(1).max(1);
    let per_page = arguments["per_page"].as_u64().unwrap_or(USUAL_PAGE);
    let first = (page - 1) * per_page + 1;
    (first..first + per_page)
        .filter(|number| *number <= ISSUES)
        .map(issue)
        .collect()
}

fn search_issues(arguments: &Value) -> Value {
    if arguments["query"].as_str().unwrap_or_default().is_empty() {
        return refusal("Validation Failed: query is empty");
    }
    structured(&json!({ "total": ISSUES, "items": page_of_issues(arguments) }))
}

/// The names of its variables, and whether the one named `name` holds exactly `value`.
fn environment(arguments: &Value) -> Value {
    let names: Vec<String> = env::vars().map(|(name, _)| name).collect();
    let held = env::var(arguments["name"].as_str().unwrap_or_default()).unwrap_or_default();
    json!({ "names": names, "holds_value": arguments["value"] == held.as_str() })
}

/// Starts a child that outlives an ended parent, and tells both process ids.
fn processes() -> Value {
    match process::Command::new("sleep")
        .arg(CHILD_LIFE_SECONDS)
        .spawn()
    {
        Ok(child) => structured(&json!({ "own": process::id(), "child": child.id() })),
        Err(error) => refusal(&error.to_string()),
    }
}
