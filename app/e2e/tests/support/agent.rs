//! An agent that starts the program and speaks MCP with it over its input and output.

use std::collections::BTreeMap;
use std::path::Path;
use std::process::{ExitStatus, Stdio};
use std::time::Duration;

use anyhow::{Context, ensure};
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio::time::timeout;

use super::mac::program;

/// The variable of the Mac that holds the key of the source.
pub(crate) const KEY_VARIABLE: &str = "CMS_TEST_KEY";
const PROTOCOL_VERSION: &str = "2025-06-18";
const ANSWER_LIMIT: Duration = Duration::from_secs(60);
const END_LIMIT: Duration = Duration::from_secs(15);

/// What the agent reads: the text parts of an answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Answer {
    pub(crate) is_failure: bool,
    pub(crate) texts: Vec<String>,
}

impl Answer {
    fn of(result: &Value) -> anyhow::Result<Self> {
        let parts = result["content"].as_array().context("no content")?;
        let texts = parts
            .iter()
            .map(|part| part["text"].as_str().map(str::to_owned));
        Ok(Self {
            is_failure: result["isError"] == true,
            texts: texts.collect::<Option<_>>().context("a part is no text")?,
        })
    }
}

/// A running program with the agent that started it.
#[derive(Debug)]
pub(crate) struct Agent {
    program: Child,
    requests: Option<ChildStdin>,
    lines: Lines<BufReader<ChildStdout>>,
    last_id: u64,
    /// Answers that came while the agent waited for another one.
    early: BTreeMap<u64, Value>,
}

impl Agent {
    /// Starts the program on `home` and greets it. `key` is the key of the source on this Mac.
    pub(crate) async fn connect(home: &Path, key: &str) -> anyhow::Result<Self> {
        let mut program = Command::new(program()?)
            .arg("serve")
            .env("CODEMODE_SANDBOX_HOME", home)
            .env(KEY_VARIABLE, key)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .kill_on_drop(true)
            .spawn()?;
        let output = program.stdout.take().context("no output")?;
        let mut agent = Self {
            requests: program.stdin.take(),
            program,
            lines: BufReader::new(output).lines(),
            last_id: 0,
            early: BTreeMap::new(),
        };
        agent.greet().await?;
        Ok(agent)
    }

    async fn greet(&mut self) -> anyhow::Result<()> {
        let parameters = json!({
            "protocolVersion": PROTOCOL_VERSION,
            "capabilities": {},
            "clientInfo": { "name": "e2e", "version": "1" }
        });
        let id = self.request("initialize", &parameters).await?;
        self.result(id).await?;
        self.send(&json!({ "jsonrpc": "2.0", "method": "notifications/initialized" }))
            .await
    }

    /// Calls a tool and waits for its answer.
    pub(crate) async fn ask(&mut self, tool: &str, arguments: Value) -> anyhow::Result<Answer> {
        let parameters = json!({ "name": tool, "arguments": arguments });
        let id = self.request("tools/call", &parameters).await?;
        self.answer(id).await
    }

    pub(crate) async fn run(&mut self, code: &str) -> anyhow::Result<Answer> {
        let id = self.begin(code).await?;
        self.answer(id).await
    }

    /// Sends a script and does not wait; the number finds its answer.
    pub(crate) async fn begin(&mut self, code: &str) -> anyhow::Result<u64> {
        let arguments = json!({ "language": "python", "code": code });
        let parameters = json!({ "name": "run_script", "arguments": arguments });
        self.request("tools/call", &parameters).await
    }

    pub(crate) async fn answer(&mut self, id: u64) -> anyhow::Result<Answer> {
        Answer::of(&self.result(id).await?)
    }

    /// Closes the connection, as an agent does that ends.
    pub(crate) fn disconnect(&mut self) {
        self.requests = None;
    }

    /// Waits for the program's own end.
    pub(crate) async fn ended(&mut self) -> anyhow::Result<ExitStatus> {
        let status = timeout(END_LIMIT, self.program.wait());
        Ok(status.await.context("the program does not end")??)
    }

    /// Kills the program, which it cannot notice.
    pub(crate) async fn kill(&mut self) -> anyhow::Result<()> {
        Ok(self.program.kill().await?)
    }

    async fn request(&mut self, method: &str, parameters: &Value) -> anyhow::Result<u64> {
        self.last_id += 1;
        let id = self.last_id;
        self.send(&json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": parameters }))
            .await?;
        Ok(id)
    }

    async fn send(&mut self, message: &Value) -> anyhow::Result<()> {
        let requests = self.requests.as_mut().context("the agent disconnected")?;
        requests
            .write_all(format!("{message}\n").as_bytes())
            .await?;
        Ok(requests.flush().await?)
    }

    async fn result(&mut self, id: u64) -> anyhow::Result<Value> {
        timeout(ANSWER_LIMIT, self.read_until(id))
            .await
            .context("no answer")?
    }

    async fn read_until(&mut self, id: u64) -> anyhow::Result<Value> {
        loop {
            if let Some(result) = self.early.remove(&id) {
                return Ok(result);
            }
            self.read_one().await?;
        }
    }

    /// Reads one line, which must be a message of the protocol.
    async fn read_one(&mut self) -> anyhow::Result<()> {
        let line = self.lines.next_line().await?.context("the program ended")?;
        let mut message: Value = serde_json::from_str(&line).context(line)?;
        ensure!(message["error"].is_null(), "refused: {message}");
        if let Some(id) = message["id"].as_u64() {
            self.early.insert(id, message["result"].take());
        }
        Ok(())
    }
}
