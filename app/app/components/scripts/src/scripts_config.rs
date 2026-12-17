//! Wires the component.

use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;

use sources::SourcesGateway;

use crate::adapters::primary::agent::mcpstdio::agent_server::AgentServer;
use crate::adapters::primary::preparation::cli::setup_command::SetupCommand;
use crate::adapters::primary::preparation::cli::setup_screen::SetupScreen;
use crate::adapters::primary::preparation::cli::terminal_style::TerminalStyle;
use crate::adapters::secondary::channel::vsock::vsock_channel_service::VsockChannelService;
use crate::adapters::secondary::clock::system::system_clock_service::SystemClockService;
use crate::adapters::secondary::functions::gateway::functions_gateway_client::FunctionsGatewayClient;
use crate::adapters::secondary::runtime::home_folder::{HomeFolder, HomeFolderTooLongError};
use crate::adapters::secondary::runtime::http::http_runtime_client::HttpRuntimeClient;
use crate::adapters::secondary::runtime::http::runtime_pins_record::RuntimePinsRecord;
use crate::adapters::secondary::sandbox::microsandbox::microsandbox_sandbox_service::MicrosandboxSandboxService;
use crate::core::application::clean_up_sandboxes_use_case::CleanUpSandboxesUseCase;
use crate::core::application::describe_functions_use_case::DescribeFunctionsUseCase;
use crate::core::application::port_errors::{RuntimeFilesError, SandboxError};
use crate::core::application::prepare_runtime_use_case::PrepareRuntimeUseCase;
use crate::core::application::run_script_use_case::RunScriptUseCase;
use crate::core::application::search_functions_use_case::SearchFunctionsUseCase;

/// Why the component cannot work on this Mac.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ScriptsConfigError {
    #[error(transparent)]
    HomeFolder(#[from] HomeFolderTooLongError),
    #[error(transparent)]
    RuntimeFiles(#[from] RuntimeFilesError),
    #[error(transparent)]
    Sandbox(#[from] SandboxError),
}

/// What this component needs from the program.
#[derive(Debug, Clone)]
pub struct ScriptsConfig {
    /// The program's own folder; it may be missing.
    pub home: PathBuf,
    /// The settings file as the user and the agent read its place.
    pub settings_path: String,
}

/// The adapters both commands need.
struct Machine {
    runtime: Arc<HttpRuntimeClient>,
    sandboxes: Arc<MicrosandboxSandboxService>,
}

impl ScriptsConfig {
    /// The MCP server over the functions of `sources`.
    ///
    /// # Errors
    /// The component cannot work in this folder.
    pub fn agent_server(&self, sources: SourcesGateway) -> Result<AgentServer, ScriptsConfigError> {
        let Machine { runtime, sandboxes } = self.machine()?;
        let functions = Arc::new(FunctionsGatewayClient::new(sources));
        let run_script = RunScriptUseCase::new(
            functions.clone(),
            runtime,
            sandboxes.clone(),
            Arc::new(VsockChannelService::default()),
            Arc::new(SystemClockService::new()),
        );
        Ok(AgentServer::new(
            SearchFunctionsUseCase::new(functions.clone()),
            DescribeFunctionsUseCase::new(functions),
            run_script,
            CleanUpSandboxesUseCase::new(sandboxes),
            &self.settings_path,
        ))
    }

    /// The command `setup`, which writes to `output`.
    ///
    /// # Errors
    /// The component cannot work in this folder.
    pub fn setup_command(
        &self,
        output: Box<dyn Write + Send>,
        style: TerminalStyle,
    ) -> Result<SetupCommand, ScriptsConfigError> {
        let Machine { runtime, sandboxes } = self.machine()?;
        let screen = Arc::new(SetupScreen::new(output, style));
        let use_case = PrepareRuntimeUseCase::new(runtime, sandboxes, screen.clone());
        Ok(SetupCommand::new(
            use_case,
            screen,
            self.settings_path.clone(),
        ))
    }

    fn machine(&self) -> Result<Machine, ScriptsConfigError> {
        self.machine_for(RuntimePinsRecord::built_in()?)
    }

    fn machine_for(&self, pins: RuntimePinsRecord) -> Result<Machine, ScriptsConfigError> {
        let folder = HomeFolder::new(self.home.clone(), &pins.version)?;
        let sandboxes = MicrosandboxSandboxService::new(folder.clone(), pins.image.clone())?;
        Ok(Machine {
            runtime: Arc::new(HttpRuntimeClient::new(folder, pins)),
            sandboxes: Arc::new(sandboxes),
        })
    }
}

#[cfg(test)]
#[path = "scripts_config_test.rs"]
mod scripts_config_test;
