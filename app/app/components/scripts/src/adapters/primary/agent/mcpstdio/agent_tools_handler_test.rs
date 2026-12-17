use async_trait::async_trait;
use rmcp::handler::server::ServerHandler;
use rmcp::model::{CallToolResult, JsonObject};

use super::super::agent_tool::ToolRefusal;
use super::{AgentTool, AgentToolsHandler};

struct SilentTool;

#[async_trait]
impl AgentTool for SilentTool {
    fn name(&self) -> &'static str {
        "silent"
    }

    async fn call(&self, _arguments: JsonObject) -> Result<CallToolResult, ToolRefusal> {
        Err(ToolRefusal(String::new()))
    }
}

#[test]
fn finds_a_tool_by_its_name_and_refuses_another() {
    let handler = AgentToolsHandler::new(vec![Box::new(SilentTool)]);

    assert_eq!(
        handler.tool("silent").ok().map(AgentTool::name),
        Some("silent")
    );
    let refusal = handler.tool("loud").err().unwrap();
    assert_eq!(refusal.message, "unknown tool: loud");
}

#[test]
fn names_the_program_and_offers_tools_only() {
    let info = AgentToolsHandler::new(Vec::new()).get_info();

    assert_eq!(info.server_info.name, "codemode-sandbox");
    assert!(info.capabilities.tools.is_some());
    assert!(info.capabilities.resources.is_none());
}
