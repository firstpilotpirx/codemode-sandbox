//! Sources that are MCP servers, each a process of its own.

mod answer_mapper;
pub(crate) mod mcp_stdio_source_client;
mod source_connection;
mod source_process;
mod source_slot;
mod tool_mapper;
mod tool_pages;
