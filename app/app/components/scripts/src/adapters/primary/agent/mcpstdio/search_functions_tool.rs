//! The tool `search_functions`.

use async_trait::async_trait;
use rmcp::model::{CallToolResult, ContentBlock, JsonObject};

use super::agent_tool::{AgentTool, ToolRefusal, request_from};
use super::function_matches_mapper::matches_text;
use crate::core::application::search_functions_use_case::{
    SearchFunctionsQuery, SearchFunctionsUseCase,
};

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct SearchFunctionsRequest {
    query: String,
    source: Option<String>,
}

/// Lets the agent find functions by words.
pub(super) struct SearchFunctionsTool {
    pub(super) use_case: SearchFunctionsUseCase,
    pub(super) settings_path: String,
}

#[async_trait]
impl AgentTool for SearchFunctionsTool {
    fn name(&self) -> &'static str {
        "search_functions"
    }

    async fn call(&self, arguments: JsonObject) -> Result<CallToolResult, ToolRefusal> {
        let request: SearchFunctionsRequest = request_from(arguments)?;
        let words = request.query.clone();
        let query = SearchFunctionsQuery {
            words: request.query,
            source: request.source,
        };
        let matches = self.use_case.execute(query).await?;
        let text = matches_text(&words, &matches, &self.settings_path);
        Ok(CallToolResult::success(vec![ContentBlock::text(text)]))
    }
}

#[cfg(test)]
#[path = "search_functions_tool_test.rs"]
mod search_functions_tool_test;
