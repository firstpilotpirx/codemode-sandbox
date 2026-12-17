//! An agent that speaks MCP with the server.

use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use rmcp::ServiceExt;
use rmcp::model::{CallToolRequestParams, CallToolResult};
use rmcp::service::{RoleClient, RunningService};
use scripts::{
    AgentServer, AgentServerError, CleanUpSandboxesUseCase, DescribeFunctionsUseCase,
    FunctionsService, RunScriptUseCase, SearchFunctionsUseCase,
};
use serde_json::{Value, from_value};
use tokio::io::{duplex, split};
use tokio::task::JoinHandle;
use tokio::time::timeout;
use tokio_util::sync::CancellationToken;

use super::FakeHost;

const PIPE_BYTES: usize = 64 * 1024;
const END_LIMIT: Duration = Duration::from_secs(4);

/// What the agent reads: the text parts of an answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ToolAnswer {
    pub(crate) is_failure: bool,
    pub(crate) texts: Vec<String>,
}

impl ToolAnswer {
    pub(crate) fn of(result: &CallToolResult) -> anyhow::Result<Self> {
        let texts = result
            .content
            .iter()
            .map(|part| part.as_text().map(|part| part.text.clone()));
        Ok(Self {
            is_failure: result.is_error == Some(true),
            texts: texts.collect::<Option<_>>().context("a part is no text")?,
        })
    }
}

/// A connected agent and the server that serves it.
#[derive(Debug)]
pub(crate) struct TestAgent {
    pub(crate) client: RunningService<RoleClient, ()>,
    pub(crate) serving: JoinHandle<Result<(), AgentServerError>>,
    /// Asks the server to end, as a signal to the program does.
    stop: CancellationToken,
}

impl TestAgent {
    pub(crate) async fn connect(
        functions: Arc<dyn FunctionsService>,
        host: Arc<FakeHost>,
    ) -> anyhow::Result<Self> {
        let (agent_side, server_side) = duplex(PIPE_BYTES);
        let (input, output) = split(server_side);
        let stop = CancellationToken::new();
        let server = agent_server(functions, host);
        let serving = tokio::spawn(server.serve(input, output, stop.clone().cancelled_owned()));
        let client = ().serve(agent_side).await?;
        Ok(Self {
            client,
            serving,
            stop,
        })
    }

    pub(crate) async fn call(
        &self,
        tool: &'static str,
        arguments: Value,
    ) -> anyhow::Result<ToolAnswer> {
        let request = CallToolRequestParams::new(tool).with_arguments(from_value(arguments)?);
        ToolAnswer::of(&self.client.call_tool(request).await?)
    }

    /// Asks the server to end and waits for it.
    pub(crate) async fn close(self) -> anyhow::Result<()> {
        self.stop.cancel();
        timeout(END_LIMIT, self.serving).await???;
        Ok(())
    }
}

pub(crate) fn agent_server(
    functions: Arc<dyn FunctionsService>,
    host: Arc<FakeHost>,
) -> AgentServer {
    AgentServer::new(
        SearchFunctionsUseCase::new(Arc::clone(&functions)),
        DescribeFunctionsUseCase::new(Arc::clone(&functions)),
        RunScriptUseCase::new(
            functions,
            host.clone(),
            host.clone(),
            host.clone(),
            host.clone(),
        ),
        CleanUpSandboxesUseCase::new(host),
        "~/.codemode-sandbox/settings.toml",
    )
}
