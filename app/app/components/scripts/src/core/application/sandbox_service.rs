//! The port to the sandboxes.

use async_trait::async_trait;

use crate::core::application::port_errors::SandboxError;
use crate::core::application::preparation_progress_service::PreparationProgressService;
use crate::core::application::script_value_object::ScriptValueObject;
use crate::core::domain::sandbox_value_object::{SandboxSpecValueObject, SandboxValueObject};
use crate::core::domain::script_result_value_object::ScriptResultValueObject;

/// Sandboxes without a network, each for one script.
#[async_trait]
pub trait SandboxService: Send + Sync {
    /// Creates a sandbox from what is on this Mac; fetches nothing.
    async fn create(
        &self,
        spec: SandboxSpecValueObject,
    ) -> Result<SandboxValueObject, SandboxError>;

    /// Creates a sandbox and fetches its image first when it is missing; only the preparation may.
    async fn create_with_fetch(
        &self,
        spec: SandboxSpecValueObject,
        progress: &dyn PreparationProgressService,
    ) -> Result<SandboxValueObject, SandboxError>;

    /// Runs the script to its end, its time limit or the loss of the sandbox.
    async fn run(
        &self,
        sandbox: &SandboxValueObject,
        script: &ScriptValueObject,
    ) -> Result<ScriptResultValueObject, SandboxError>;

    /// Deletes the sandbox and frees its slot; trouble goes to the program's log, since the next
    /// start removes what is left.
    async fn destroy(&self, sandbox: &SandboxValueObject);

    /// Removes the sandboxes of programs that no longer run, and no other.
    async fn remove_left_over(&self) -> Result<(), SandboxError>;

    /// Refuses every new sandbox and stops the live ones, so each running script ends as lost.
    async fn close(&self);
}
