//! Serves one agent from its first request to the end of the program.

use std::fmt::{self, Debug, Display, Formatter};
use std::sync::Arc;

use rmcp::ServiceExt;
use tokio::io::{AsyncRead, AsyncWrite};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

use super::agent_tools_handler::AgentToolsHandler;
use super::closing_reader::ClosingReader;
use super::describe_functions_tool::DescribeFunctionsTool;
use super::run_script_tool::RunScriptTool;
use super::search_functions_tool::SearchFunctionsTool;
use crate::core::application::clean_up_sandboxes_use_case::CleanUpSandboxesUseCase;
use crate::core::application::describe_functions_use_case::DescribeFunctionsUseCase;
use crate::core::application::run_script_use_case::RunScriptUseCase;
use crate::core::application::search_functions_use_case::SearchFunctionsUseCase;

/// The agent did not speak MCP.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the agent could not be served: {0}")]
pub struct AgentServerError(String);

impl AgentServerError {
    fn of(reason: impl Display) -> Self {
        Self(reason.to_string())
    }
}

/// The MCP server: three tools for one agent.
pub struct AgentServer {
    handler: AgentToolsHandler,
    running: TaskTracker,
    clean_up: CleanUpSandboxesUseCase,
}

impl AgentServer {
    /// `settings_path` is how the agent reads the place of the settings file.
    #[must_use]
    pub fn new(
        search: SearchFunctionsUseCase,
        describe: DescribeFunctionsUseCase,
        run_script: RunScriptUseCase,
        clean_up: CleanUpSandboxesUseCase,
        settings_path: &str,
    ) -> Self {
        let running = TaskTracker::new();
        let handler = AgentToolsHandler::new(vec![
            Box::new(SearchFunctionsTool {
                use_case: search,
                settings_path: settings_path.to_owned(),
            }),
            Box::new(DescribeFunctionsTool {
                use_case: describe,
                settings_path: settings_path.to_owned(),
            }),
            Box::new(RunScriptTool {
                use_case: Arc::new(run_script),
                running: running.clone(),
            }),
        ]);
        Self {
            handler,
            running,
            clean_up,
        }
    }

    /// Answers the agent until it closes `input` or `asked_to_end` is ready. Then no new script
    /// starts, the running ones are stopped, and it returns when the last sandbox is deleted.
    ///
    /// # Errors
    /// The other side did not speak MCP.
    pub async fn serve<R, W>(
        self,
        input: R,
        output: W,
        asked_to_end: impl Future<Output = ()> + Send,
    ) -> Result<(), AgentServerError>
    where
        R: AsyncRead + Send + Unpin + 'static,
        W: AsyncWrite + Send + Unpin + 'static,
    {
        if let Err(error) = self.clean_up.execute_at_start().await {
            log::warn!("sandboxes of an earlier run could not be removed: {error}");
        }
        let end = CancellationToken::new();
        let input = ClosingReader::new(input, end.clone());
        let talk = talk(self.handler, input, output, end.clone());
        let stop_scripts = async {
            tokio::select! {
                () = asked_to_end => end.cancel(),
                () = end.cancelled() => {}
            }
            self.clean_up.execute_at_end().await;
        };
        let (outcome, ()) = tokio::join!(talk, stop_scripts);
        self.running.close();
        self.running.wait().await;
        outcome
    }
}

/// Speaks MCP until `end`, and sets `end` when the agent stopped first.
async fn talk<R, W>(
    handler: AgentToolsHandler,
    input: R,
    output: W,
    end: CancellationToken,
) -> Result<(), AgentServerError>
where
    R: AsyncRead + Send + Unpin + 'static,
    W: AsyncWrite + Send + Unpin + 'static,
{
    let outcome = match handler.serve_with_ct((input, output), end.clone()).await {
        Ok(session) => session
            .waiting()
            .await
            .map(drop)
            .map_err(AgentServerError::of),
        Err(error) => failed_start(error, &end),
    };
    end.cancel();
    outcome
}

/// An end before the agent spoke is a usual end.
fn failed_start(error: impl Display, end: &CancellationToken) -> Result<(), AgentServerError> {
    if end.is_cancelled() {
        Ok(())
    } else {
        Err(AgentServerError::of(error))
    }
}

impl Debug for AgentServer {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AgentServer")
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
#[path = "agent_server_test.rs"]
mod agent_server_test;
