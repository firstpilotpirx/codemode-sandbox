//! Leaving no sandbox behind, at the program's start and at its end.

use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use crate::core::application::port_errors::SandboxError;
use crate::core::application::sandbox_service::SandboxService;

/// Removes sandboxes nobody needs any more.
pub struct CleanUpSandboxesUseCase {
    sandboxes: Arc<dyn SandboxService>,
}

impl CleanUpSandboxesUseCase {
    #[must_use]
    pub const fn new(sandboxes: Arc<dyn SandboxService>) -> Self {
        Self { sandboxes }
    }

    /// Removes what programs that were killed left; those of running programs stay.
    ///
    /// # Errors
    /// A left sandbox could not be removed.
    pub async fn execute_at_start(&self) -> Result<(), SandboxError> {
        self.sandboxes.remove_left_over().await
    }

    /// Stops this program's own sandboxes and refuses new ones. The scripts in them end as lost;
    /// wait for their use cases before the program exits.
    pub async fn execute_at_end(&self) {
        self.sandboxes.close().await;
    }
}

impl Debug for CleanUpSandboxesUseCase {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("CleanUpSandboxesUseCase")
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
#[path = "clean_up_sandboxes_use_case_test.rs"]
mod clean_up_sandboxes_use_case_test;
