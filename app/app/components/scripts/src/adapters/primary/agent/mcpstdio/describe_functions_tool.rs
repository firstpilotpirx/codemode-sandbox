//! The tool `describe_functions`.

use async_trait::async_trait;
use rmcp::model::{CallToolResult, ContentBlock, JsonObject};

use super::agent_tool::{AgentTool, ToolRefusal, request_from};
use super::described_functions_mapper::descriptions_text;
use crate::core::application::describe_functions_use_case::{
    DescribeFunctionsQuery, DescribeFunctionsUseCase,
};

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct DescribeFunctionsRequest {
    names: Vec<String>,
}

/// Lets the agent read how to call the functions it names.
pub(super) struct DescribeFunctionsTool {
    pub(super) use_case: DescribeFunctionsUseCase,
    pub(super) settings_path: String,
}

#[async_trait]
impl AgentTool for DescribeFunctionsTool {
    fn name(&self) -> &'static str {
        "describe_functions"
    }

    async fn call(&self, arguments: JsonObject) -> Result<CallToolResult, ToolRefusal> {
        let request: DescribeFunctionsRequest = request_from(arguments)?;
        let query = DescribeFunctionsQuery {
            names: request.names,
        };
        let described = self.use_case.execute(query).await?;
        let text = descriptions_text(&described, &self.settings_path);
        Ok(CallToolResult::success(vec![ContentBlock::text(text)]))
    }
}

#[cfg(test)]
#[path = "describe_functions_tool_test.rs"]
mod describe_functions_tool_test;
