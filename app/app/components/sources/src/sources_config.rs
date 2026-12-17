use std::{
    collections::BTreeMap,
    fmt,
    path::{Path, PathBuf},
    sync::Arc,
};

use crate::{
    adapters::{
        primary::functions::gateway::sources_gateway::SourcesGateway,
        secondary::{
            settings::filesystem::toml_settings_repository::TomlSettingsRepository,
            source::mcpstdio::mcp_stdio_source_client::McpStdioSourceClient,
        },
    },
    core::application::{
        call_function_use_case::CallFunctionUseCase, close_sources_use_case::CloseSourcesUseCase,
        list_functions_use_case::ListFunctionsUseCase, read_limits_use_case::ReadLimitsUseCase,
    },
};

/// What this component needs from the program.
pub struct SourcesConfig {
    /// The settings file; it may be missing.
    pub settings_path: PathBuf,
    /// The variables of the program itself, by name. A source gets only those meant for it.
    pub environment: BTreeMap<String, String>,
}

impl SourcesConfig {
    /// Wires the component. No source starts before its first need.
    #[must_use]
    pub fn build(self) -> SourcesGateway {
        let home = self.environment.get("HOME").map(Path::new);
        let settings = Arc::new(TomlSettingsRepository::new(self.settings_path, home));
        let sources = Arc::new(McpStdioSourceClient::new(self.environment));
        SourcesGateway::new(
            ReadLimitsUseCase::new(settings.clone()),
            ListFunctionsUseCase::new(settings.clone(), sources.clone()),
            CallFunctionUseCase::new(settings, sources.clone()),
            CloseSourcesUseCase::new(sources),
        )
    }
}

impl fmt::Debug for SourcesConfig {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SourcesConfig")
            .field("settings_path", &self.settings_path)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
#[path = "sources_config_test.rs"]
mod sources_config_test;
