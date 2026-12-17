//! Fetching what is needed to run scripts.

use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use crate::core::application::port_errors::{RuntimeFilesError, SandboxError};
use crate::core::application::preparation_progress_service::PreparationProgressService;
use crate::core::application::runtime_service::RuntimeService;
use crate::core::application::sandbox_service::SandboxService;
use crate::core::application::script_value_object::ScriptValueObject;
use crate::core::domain::preparation_step_enum::PreparationStepEnum;
use crate::core::domain::sandbox_value_object::{SandboxSpecValueObject, SandboxValueObject};
use crate::core::domain::script_result_value_object::ScriptResultValueObject;

/// How a preparation went well.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreparationOutcomeEnum {
    Prepared,
    /// Everything was there; nothing was fetched.
    AlreadyReady,
}

/// Why a preparation failed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum PrepareRuntimeError {
    #[error(transparent)]
    RuntimeFiles(#[from] RuntimeFilesError),
    #[error(transparent)]
    Sandbox(#[from] SandboxError),
    #[error("the test script did not run: {0}")]
    TestScript(String),
}

/// Makes this Mac ready to run scripts.
pub struct PrepareRuntimeUseCase {
    runtime: Arc<dyn RuntimeService>,
    sandboxes: Arc<dyn SandboxService>,
    progress: Arc<dyn PreparationProgressService>,
}

impl PrepareRuntimeUseCase {
    #[must_use]
    pub const fn new(
        runtime: Arc<dyn RuntimeService>,
        sandboxes: Arc<dyn SandboxService>,
        progress: Arc<dyn PreparationProgressService>,
    ) -> Self {
        Self {
            runtime,
            sandboxes,
            progress,
        }
    }

    /// Fetches what is missing, proves it with one script and records it last.
    ///
    /// # Errors
    /// A step failed; nothing is recorded as ready.
    pub async fn execute(&self) -> Result<PreparationOutcomeEnum, PrepareRuntimeError> {
        if self.runtime.is_ready().await {
            return Ok(PreparationOutcomeEnum::AlreadyReady);
        }
        self.prepare()
            .await
            .map(|()| PreparationOutcomeEnum::Prepared)
    }

    /// Does every step in its order.
    async fn prepare(&self) -> Result<(), PrepareRuntimeError> {
        self.step(PreparationStepEnum::VmRuntime, self.install())
            .await?;
        let script = ScriptValueObject::test_script();
        let sandbox = self
            .step(PreparationStepEnum::PythonImage, self.fetch_image(&script))
            .await?;
        self.step(
            PreparationStepEnum::TestScript,
            self.prove(&sandbox, &script),
        )
        .await
    }

    async fn install(&self) -> Result<(), PrepareRuntimeError> {
        Ok(self.runtime.install(self.progress.as_ref()).await?)
    }

    /// Fetches the image and gives the sandbox that was made from it.
    async fn fetch_image(
        &self,
        script: &ScriptValueObject,
    ) -> Result<SandboxValueObject, PrepareRuntimeError> {
        let spec = SandboxSpecValueObject {
            time_limit: script.time_limit,
        };
        let progress = self.progress.as_ref();
        Ok(self.sandboxes.create_with_fetch(spec, progress).await?)
    }

    /// Records the runtime as ready once the test script ran.
    async fn prove(
        &self,
        sandbox: &SandboxValueObject,
        script: &ScriptValueObject,
    ) -> Result<(), PrepareRuntimeError> {
        self.run_test(sandbox, script).await?;
        Ok(self.runtime.mark_ready().await?)
    }

    async fn run_test(
        &self,
        sandbox: &SandboxValueObject,
        script: &ScriptValueObject,
    ) -> Result<(), PrepareRuntimeError> {
        let result = self.sandboxes.run(sandbox, script).await;
        self.sandboxes.destroy(sandbox).await;
        require_success(&result?)
    }

    /// Does one step and reports its start and its end.
    async fn step<T>(
        &self,
        step: PreparationStepEnum,
        work: impl Future<Output = Result<T, PrepareRuntimeError>> + Send,
    ) -> Result<T, PrepareRuntimeError> {
        self.progress.started(step);
        let outcome = work.await;
        if outcome.is_ok() {
            self.progress
                .succeeded(step, self.runtime.versions().of(step));
        } else {
            self.progress.failed(step);
        }
        outcome
    }
}

fn require_success(result: &ScriptResultValueObject) -> Result<(), PrepareRuntimeError> {
    if result.is_success() {
        Ok(())
    } else {
        Err(PrepareRuntimeError::TestScript(result.error_tail.text()))
    }
}

impl Debug for PrepareRuntimeUseCase {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PrepareRuntimeUseCase")
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
#[path = "prepare_runtime_use_case_test.rs"]
mod prepare_runtime_use_case_test;
