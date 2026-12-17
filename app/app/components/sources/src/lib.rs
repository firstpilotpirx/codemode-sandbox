//! The sources: MCP servers the settings name, their functions and calls to them.

mod adapters;
mod core;
mod sources_config;

pub use adapters::primary::functions::gateway::{
    function_list_response::{FunctionListResponse, FunctionResponse, UnavailableSourceResponse},
    limits_response::LimitsResponse,
    sources_gateway::SourcesGateway,
};
pub use core::domain::{
    function_call_error::FunctionCallError,
    function_call_error_kind_enum::FunctionCallErrorKindEnum,
    settings_mistake_error::SettingsMistakeError,
};
pub use sources_config::SourcesConfig;

#[cfg(test)]
#[path = "lib_test.rs"]
mod lib_test;
