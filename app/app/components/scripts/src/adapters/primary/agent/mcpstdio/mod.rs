//! The MCP server over standard input and output.

pub(crate) mod agent_server;
mod agent_tool;
mod agent_tools_handler;
mod closing_reader;
mod describe_functions_tool;
mod described_functions_mapper;
mod function_matches_mapper;
mod run_script_tool;
mod script_result_mapper;
mod search_functions_tool;
mod sources_text;

#[cfg(test)]
#[path = "mod_test.rs"]
mod mod_test;
