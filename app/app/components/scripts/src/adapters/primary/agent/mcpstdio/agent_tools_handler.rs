//! Answers the MCP requests of the agent.

use std::future::ready;

use rmcp::ErrorData;
use rmcp::handler::server::ServerHandler;
use rmcp::model::{
    CallToolRequestParams, CallToolResponse, CallToolResult, Implementation, ListToolsResult,
    PaginatedRequestParams, ServerCapabilities, ServerConfig,
};
use rmcp::service::{RequestContext, RoleServer};

use super::agent_tool::{AgentTool, tool_list};

const PROGRAM: &str = "codemode-sandbox";

/// The tools, under their names.
pub(super) struct AgentToolsHandler {
    tools: Vec<Box<dyn AgentTool>>,
}

impl AgentToolsHandler {
    pub(super) fn new(tools: Vec<Box<dyn AgentTool>>) -> Self {
        Self { tools }
    }

    fn tool(&self, name: &str) -> Result<&dyn AgentTool, ErrorData> {
        self.tools
            .iter()
            .find(|tool| tool.name() == name)
            .map(AsRef::as_ref)
            .ok_or_else(|| ErrorData::invalid_params(format!("unknown tool: {name}"), None))
    }
}

impl ServerHandler for AgentToolsHandler {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(PROGRAM, env!("CARGO_PKG_VERSION")))
    }

    fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl Future<Output = Result<ListToolsResult, ErrorData>> + Send {
        let tools = tool_list()
            .map(ListToolsResult::with_all_items)
            .map_err(|error| ErrorData::internal_error(error.to_string(), None));
        ready(tools)
    }

    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> Result<CallToolResponse, ErrorData> {
        let tool = self.tool(&request.name)?;
        let answer = tool.call(request.arguments.unwrap_or_default()).await;
        Ok(answer.unwrap_or_else(CallToolResult::from).into())
    }
}

#[cfg(test)]
#[path = "agent_tools_handler_test.rs"]
mod agent_tools_handler_test;
