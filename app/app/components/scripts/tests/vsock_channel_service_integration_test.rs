//! The host's end of the channel, over a real Unix socket.

use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use async_trait::async_trait;
use scripts::{
    CallError, CallErrorKindEnum, CallHandlerService, ChannelService, FunctionCallValueObject,
    SandboxValueObject, VsockChannelService,
};
use serde_json::{Value, json};
use tempfile::TempDir;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::UnixStream;
use tokio::sync::Barrier;
use tokio::task::JoinSet;

const MIB: usize = 1024 * 1024;
const MAX_AT_ONCE: usize = 16;
const LONG: Duration = Duration::from_secs(3600);

/// Says what it was asked, refuses, answers hugely, waits for others or never ends.
struct Functions(Barrier);

#[async_trait]
impl CallHandlerService for Functions {
    async fn handle(&self, call: FunctionCallValueObject) -> Result<String, CallError> {
        match call.function.as_str() {
            "t.refuse" => Err(CallError {
                kind: CallErrorKindEnum::Refused,
                function: call.function,
                message: "query is \"empty\"".to_owned(),
            }),
            "t.huge" => Ok(format!("\"{}\"", "x".repeat(16 * MIB))),
            "t.largest" => Ok(format!("\"{}\"", "x".repeat(16 * MIB - 2))),
            "t.together" => {
                self.0.wait().await;
                Ok("\"met\"".to_owned())
            }
            "t.endless" => {
                tokio::time::sleep(LONG).await;
                Ok("null".to_owned())
            }
            _ => Ok(format!("[{}]", call.arguments)),
        }
    }
}

struct OpenChannel {
    service: VsockChannelService,
    sandbox: SandboxValueObject,
    _folder: TempDir,
}

impl OpenChannel {
    async fn new() -> Result<Self> {
        let folder = tempfile::tempdir_in("/tmp")?;
        let sandbox = SandboxValueObject {
            slot: 1,
            socket_path: folder.path().join("s").display().to_string(),
        };
        let service = VsockChannelService::default();
        let functions = Functions(Barrier::new(MAX_AT_ONCE));
        service.open(&sandbox, Arc::new(functions)).await?;
        Ok(Self {
            service,
            sandbox,
            _folder: folder,
        })
    }

    async fn connect(&self) -> Result<UnixStream> {
        Ok(UnixStream::connect(&self.sandbox.socket_path).await?)
    }

    async fn send(&self, line: &[u8]) -> Result<Value> {
        answer_to(self.connect().await?, line).await
    }

    async fn call(&self, function: &str) -> Result<Value> {
        self.send(&request(function)).await
    }
}

fn request(function: &str) -> Vec<u8> {
    format!(
        "{}\n",
        json!({"function": function, "arguments": {"b": 1, "a": "x"}})
    )
    .into_bytes()
}

async fn answer_to(mut stream: UnixStream, line: &[u8]) -> Result<Value> {
    stream.write_all(line).await?;
    let mut answer = Vec::new();
    stream.read_to_end(&mut answer).await?;
    Ok(serde_json::from_slice(&answer)?)
}

fn error_of(answer: &Value) -> (&str, &str) {
    let part = |name| answer["error"][name].as_str().unwrap_or_default();
    (part("kind"), part("message"))
}

#[tokio::test]
async fn one_call_gets_its_answer_on_its_own_connection() {
    let channel = OpenChannel::new().await.unwrap();

    let answer = channel.call("t.echo").await.unwrap();

    assert_eq!(answer, json!({"ok": [{"b": 1, "a": "x"}]}));
}

#[tokio::test]
async fn a_refused_call_gets_the_kind_and_the_message() {
    let channel = OpenChannel::new().await.unwrap();

    let answer = channel.call("t.refuse").await.unwrap();

    assert_eq!(error_of(&answer), ("refused", "query is \"empty\""));
}

#[tokio::test]
async fn sixteen_calls_run_at_once() {
    let channel = OpenChannel::new().await.unwrap();
    let mut calls = JoinSet::new();
    for _ in 0..MAX_AT_ONCE {
        let stream = channel.connect().await.unwrap();
        calls.spawn(async move { answer_to(stream, &request("t.together")).await });
    }

    let answers = calls.join_all().await;

    for answer in answers {
        assert_eq!(answer.unwrap(), json!({"ok": "met"}));
    }
}

#[tokio::test]
async fn one_call_more_is_refused_and_names_the_limit() {
    let channel = OpenChannel::new().await.unwrap();
    let mut busy = Vec::new();
    for _ in 0..MAX_AT_ONCE {
        let mut stream = channel.connect().await.unwrap();
        stream.write_all(&request("t.endless")).await.unwrap();
        busy.push(stream);
    }

    let answer = channel.call("t.echo").await.unwrap();

    let (kind, message) = error_of(&answer);
    assert_eq!(kind, "limit_passed");
    assert!(message.contains("16"), "{message}");
}

#[tokio::test]
async fn a_request_over_one_mebibyte_is_refused() {
    let channel = OpenChannel::new().await.unwrap();
    let mut stream = channel.connect().await.unwrap();
    let line = json!({"function": "t.echo", "arguments": {"a": "x".repeat(MIB)}}).to_string();
    stream.write_all(line.as_bytes()).await.unwrap();
    stream.shutdown().await.unwrap();

    let answer = answer_to(stream, b"").await.unwrap();

    let (kind, message) = error_of(&answer);
    assert_eq!(kind, "limit_passed");
    assert!(message.contains("1048576"), "{message}");
}

#[tokio::test]
async fn a_request_of_exactly_one_mebibyte_is_taken() {
    let channel = OpenChannel::new().await.unwrap();
    let empty = json!({"function": "t.echo", "arguments": {"a": ""}}).to_string();
    let text = "x".repeat(MIB - empty.len());
    let line = json!({"function": "t.echo", "arguments": {"a": text}}).to_string();

    let answer = channel.send(format!("{line}\n").as_bytes()).await.unwrap();

    assert_eq!(line.len(), MIB);
    assert_eq!(answer["ok"][0]["a"], json!(text));
}

#[tokio::test]
async fn an_answer_over_sixteen_mebibytes_is_refused() {
    let channel = OpenChannel::new().await.unwrap();

    let largest = channel.call("t.largest").await.unwrap();
    let answer = channel.call("t.huge").await.unwrap();

    assert!(largest["ok"].is_string());
    let (kind, message) = error_of(&answer);
    assert_eq!(kind, "limit_passed");
    assert!(message.contains("16777216"), "{message}");
}

#[tokio::test]
async fn what_is_no_call_is_refused_as_such() {
    let channel = OpenChannel::new().await.unwrap();

    for line in [
        "hello\n",
        "{}\n",
        "{\"function\": \"a\", \"arguments\": [1]}\n",
    ] {
        let answer = channel.send(line.as_bytes()).await.unwrap();
        assert_eq!(error_of(&answer).0, "bad_request", "{line}");
    }
}

#[tokio::test]
async fn after_the_end_open_calls_are_cut_and_no_new_one_is_taken() {
    let channel = OpenChannel::new().await.unwrap();
    let mut open = channel.connect().await.unwrap();
    open.write_all(&request("t.endless")).await.unwrap();

    channel.service.close(&channel.sandbox).await;

    let mut rest = Vec::new();
    let _ = open.read_to_end(&mut rest).await;
    assert_eq!(rest, b"");
    assert!(channel.connect().await.is_err());
}

#[tokio::test]
async fn a_socket_that_cannot_be_opened_is_an_error() {
    let sandbox = SandboxValueObject {
        slot: 1,
        socket_path: "/nowhere/s".to_owned(),
    };
    let functions = Arc::new(Functions(Barrier::new(1)));

    let outcome = VsockChannelService::default()
        .open(&sandbox, functions)
        .await;

    assert!(outcome.is_err());
}
