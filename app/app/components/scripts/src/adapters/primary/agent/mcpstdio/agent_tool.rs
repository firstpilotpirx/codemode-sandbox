//! What the tools of the agent have in common.

use std::error::Error;

use async_trait::async_trait;
use rmcp::model::{CallToolResult, ContentBlock, JsonObject, Tool};
use serde::de::DeserializeOwned;
use serde_json::{Value, from_str, from_value};

const TOOLS: &str = include_str!("agent_tools.json");

/// One action the agent can take.
#[async_trait]
pub(super) trait AgentTool: Send + Sync {
    fn name(&self) -> &'static str;

    async fn call(&self, arguments: JsonObject) -> Result<CallToolResult, ToolRefusal>;
}

/// Why an action was not taken, in words for the agent.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct ToolRefusal(pub(super) String);

impl<E: Error> From<E> for ToolRefusal {
    fn from(error: E) -> Self {
        Self(error.to_string())
    }
}

impl From<ToolRefusal> for CallToolResult {
    fn from(refusal: ToolRefusal) -> Self {
        Self::error(vec![ContentBlock::text(refusal.0)])
    }
}

/// The names, descriptions and parameters the agent reads.
pub(super) fn tool_list() -> Result<Vec<Tool>, serde_json::Error> {
    from_str(TOOLS)
}

pub(super) fn request_from<T: DeserializeOwned>(arguments: JsonObject) -> Result<T, ToolRefusal> {
    from_value(Value::Object(arguments))
        .map_err(|error| ToolRefusal(format!("The arguments are wrong: {error}")))
}

#[cfg(test)]
#[path = "agent_tool_test.rs"]
mod agent_tool_test;
