//! The port to the one way out of a sandbox.

use std::sync::Arc;

use async_trait::async_trait;

use crate::core::application::call_handler_service::CallHandlerService;
use crate::core::application::port_errors::ChannelError;
use crate::core::domain::sandbox_value_object::SandboxValueObject;

/// Takes the calls of a script out of its sandbox.
#[async_trait]
pub trait ChannelService: Send + Sync {
    /// Hands every call that arrives on the sandbox's socket to `handler`.
    async fn open(
        &self,
        sandbox: &SandboxValueObject,
        handler: Arc<dyn CallHandlerService>,
    ) -> Result<(), ChannelError>;

    /// Ends the calls still open and accepts nothing more.
    async fn close(&self, sandbox: &SandboxValueObject);
}
