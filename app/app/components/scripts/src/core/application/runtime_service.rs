//! The port to the files a sandbox runs with.

use async_trait::async_trait;

use crate::core::application::port_errors::RuntimeFilesError;
use crate::core::application::preparation_progress_service::PreparationProgressService;
use crate::core::domain::preparation_step_enum::RuntimeVersionsValueObject;

/// The pinned VM runtime on this Mac.
#[async_trait]
pub trait RuntimeService: Send + Sync {
    /// Whether an earlier preparation of exactly these versions was completed.
    async fn is_ready(&self) -> bool;

    fn versions(&self) -> RuntimeVersionsValueObject;

    /// Downloads the runtime, compares its hash and puts it in place, all or nothing.
    async fn install(
        &self,
        progress: &dyn PreparationProgressService,
    ) -> Result<(), RuntimeFilesError>;

    /// Records that everything is there and works.
    async fn mark_ready(&self) -> Result<(), RuntimeFilesError>;
}
