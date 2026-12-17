//! Who answers the calls of a script.

use async_trait::async_trait;

use crate::core::domain::function_call_value_object::{CallError, FunctionCallValueObject};

/// Answers the calls of one script.
#[async_trait]
pub trait CallHandlerService: Send + Sync {
    /// Gives the answer as JSON text.
    async fn handle(&self, call: FunctionCallValueObject) -> Result<String, CallError>;
}
