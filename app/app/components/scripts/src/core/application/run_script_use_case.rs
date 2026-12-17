//! Running one script in a sandbox of its own.

use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;
use std::time::Duration;

use crate::core::application::channel_service::ChannelService;
use crate::core::application::clock_service::ClockService;
use crate::core::application::functions_service::FunctionsService;
use crate::core::application::port_errors::{ChannelError, SandboxError, SettingsError};
use crate::core::application::runtime_service::RuntimeService;
use crate::core::application::sandbox_service::SandboxService;
use crate::core::application::script_call_handler::ScriptCallHandler;
use crate::core::application::script_value_object::ScriptValueObject;
use crate::core::domain::limits_value_object::TimeLimitTooLongError;
use crate::core::domain::sandbox_value_object::{SandboxSpecValueObject, SandboxValueObject};
use crate::core::domain::script_result_value_object::ScriptResultValueObject;

/// What the agent asks to run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RunScriptCommand {
    pub code: String,
    pub time_limit: Option<Duration>,
}

/// Why a script did not run.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RunScriptError {
    #[error(transparent)]
    Settings(#[from] SettingsError),
    #[error(transparent)]
    TimeLimitTooLong(#[from] TimeLimitTooLongError),
    #[error("the files for running scripts are missing")]
    NotPrepared,
    #[error(transparent)]
    Sandbox(#[from] SandboxError),
    #[error(transparent)]
    Channel(#[from] ChannelError),
}

/// Runs a script and leaves no sandbox behind.
pub struct RunScriptUseCase {
    functions: Arc<dyn FunctionsService>,
    runtime: Arc<dyn RuntimeService>,
    sandboxes: Arc<dyn SandboxService>,
    channels: Arc<dyn ChannelService>,
    clock: Arc<dyn ClockService>,
}

impl RunScriptUseCase {
    #[must_use]
    pub const fn new(
        functions: Arc<dyn FunctionsService>,
        runtime: Arc<dyn RuntimeService>,
        sandboxes: Arc<dyn SandboxService>,
        channels: Arc<dyn ChannelService>,
        clock: Arc<dyn ClockService>,
    ) -> Self {
        Self {
            functions,
            runtime,
            sandboxes,
            channels,
            clock,
        }
    }

    /// Runs the script to its end. Never drop the future before it is done: only its end deletes
    /// the sandbox. [`SandboxService::close`] ends it early.
    ///
    /// # Errors
    /// The script did not start, or its sandbox could not be used.
    pub async fn execute(
        &self,
        command: RunScriptCommand,
    ) -> Result<ScriptResultValueObject, RunScriptError> {
        let script = self.script_of(command).await?;
        let sandbox = self.create_sandbox(&script).await?;
        let outcome = self.run_in(&sandbox, &script).await;
        self.sandboxes.destroy(&sandbox).await;
        outcome
    }

    /// The script with the limits the settings give it at this moment.
    async fn script_of(
        &self,
        command: RunScriptCommand,
    ) -> Result<ScriptValueObject, RunScriptError> {
        let limits = self.functions.read_limits().await?;
        Ok(ScriptValueObject {
            code: command.code,
            time_limit: limits.time_limit_for(command.time_limit)?,
            result_bytes: limits.result_bytes,
        })
    }

    async fn create_sandbox(
        &self,
        script: &ScriptValueObject,
    ) -> Result<SandboxValueObject, RunScriptError> {
        if !self.runtime.is_ready().await {
            return Err(RunScriptError::NotPrepared);
        }
        let spec = SandboxSpecValueObject {
            time_limit: script.time_limit,
        };
        Ok(self.sandboxes.create(spec).await?)
    }

    async fn run_in(
        &self,
        sandbox: &SandboxValueObject,
        script: &ScriptValueObject,
    ) -> Result<ScriptResultValueObject, RunScriptError> {
        let handler = ScriptCallHandler::new(
            Arc::clone(&self.functions),
            Arc::clone(&self.clock),
            script.time_limit,
        );
        self.channels.open(sandbox, Arc::new(handler)).await?;
        let result = self.sandboxes.run(sandbox, script).await;
        self.channels.close(sandbox).await;
        Ok(result?)
    }
}

impl Debug for RunScriptUseCase {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RunScriptUseCase")
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
#[path = "run_script_use_case_test.rs"]
mod run_script_use_case_test;
