//! The port to the sources and their settings.

use std::time::Duration;

use async_trait::async_trait;

use crate::core::application::port_errors::SettingsError;
use crate::core::domain::function_call_value_object::{CallError, FunctionCallValueObject};
use crate::core::domain::function_catalog_value_object::FunctionCatalogValueObject;
use crate::core::domain::limits_value_object::LimitsValueObject;

/// The functions of all sources; the settings are read again at each question.
#[async_trait]
pub trait FunctionsService: Send + Sync {
    async fn read_limits(&self) -> Result<LimitsValueObject, SettingsError>;

    async fn list(&self) -> Result<FunctionCatalogValueObject, SettingsError>;

    /// Gives the answer as JSON text, or an error before `time_left` is over.
    async fn call(
        &self,
        call: &FunctionCallValueObject,
        time_left: Duration,
    ) -> Result<String, CallError>;
}
