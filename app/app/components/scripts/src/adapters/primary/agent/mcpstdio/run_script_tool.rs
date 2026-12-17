//! The tool `run_script`.

use std::num::NonZeroU64;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use rmcp::model::{CallToolResult, JsonObject};
use tokio_util::task::TaskTracker;

use super::agent_tool::{AgentTool, ToolRefusal, request_from};
use super::script_result_mapper::{not_run_answer, script_answer};
use crate::core::application::run_script_use_case::{
    RunScriptCommand, RunScriptError, RunScriptUseCase,
};
use crate::core::domain::script_result_value_object::ScriptResultValueObject;

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct RunScriptRequest {
    #[serde(rename = "language")]
    _language: LanguageEnum,
    code: String,
    timeout_seconds: Option<NonZeroU64>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
enum LanguageEnum {
    Python,
}

fn command_from(request: RunScriptRequest) -> RunScriptCommand {
    RunScriptCommand {
        code: request.code,
        time_limit: request
            .timeout_seconds
            .map(NonZeroU64::get)
            .map(Duration::from_secs),
    }
}

/// Lets the agent run a script.
pub(super) struct RunScriptTool {
    pub(super) use_case: Arc<RunScriptUseCase>,
    /// The scripts that run now. Each goes on to its end when nobody waits for it any more, since
    /// only its end deletes its sandbox.
    pub(super) running: TaskTracker,
}

#[async_trait]
impl AgentTool for RunScriptTool {
    fn name(&self) -> &'static str {
        "run_script"
    }

    async fn call(&self, arguments: JsonObject) -> Result<CallToolResult, ToolRefusal> {
        let command = command_from(request_from(arguments)?);
        let use_case = Arc::clone(&self.use_case);
        let script = async move { use_case.execute(command).await };
        let outcome = self.running.spawn(script).await?;
        Ok(answer_to(&outcome))
    }
}

fn answer_to(outcome: &Result<ScriptResultValueObject, RunScriptError>) -> CallToolResult {
    outcome.as_ref().map_or_else(not_run_answer, script_answer)
}

#[cfg(test)]
#[path = "run_script_tool_test.rs"]
mod run_script_tool_test;
