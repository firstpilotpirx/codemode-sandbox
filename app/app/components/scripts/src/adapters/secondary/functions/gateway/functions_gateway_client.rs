//! Reaches the functions of the sources.

use std::time::Duration;

use async_trait::async_trait;
use sources::{LimitsResponse, SettingsMistakeError, SourcesGateway};

use super::call_error_mapper::call_error_from;
use super::function_catalog_mapper::catalog_from;
use crate::core::application::functions_service::FunctionsService;
use crate::core::application::port_errors::SettingsError;
use crate::core::domain::function_call_value_object::{CallError, FunctionCallValueObject};
use crate::core::domain::function_catalog_value_object::FunctionCatalogValueObject;
use crate::core::domain::limits_value_object::LimitsValueObject;

/// The functions behind the gateway of `sources`.
#[derive(Debug, Clone)]
pub struct FunctionsGatewayClient {
    sources: SourcesGateway,
}

impl FunctionsGatewayClient {
    #[must_use]
    pub const fn new(sources: SourcesGateway) -> Self {
        Self { sources }
    }
}

#[async_trait]
impl FunctionsService for FunctionsGatewayClient {
    async fn read_limits(&self) -> Result<LimitsValueObject, SettingsError> {
        self.sources
            .read_limits()
            .await
            .map(|limits| limits_from(&limits))
            .map_err(|mistake| mistake_from(&mistake))
    }

    async fn list(&self) -> Result<FunctionCatalogValueObject, SettingsError> {
        self.sources
            .list_functions()
            .await
            .map(catalog_from)
            .map_err(|mistake| mistake_from(&mistake))
    }

    async fn call(
        &self,
        call: &FunctionCallValueObject,
        time_left: Duration,
    ) -> Result<String, CallError> {
        self.sources
            .call_function(&call.function, &call.arguments, time_left)
            .await
            .map_err(call_error_from)
    }
}

fn limits_from(limits: &LimitsResponse) -> LimitsValueObject {
    LimitsValueObject {
        time_limit: Duration::from_secs(limits.timeout_seconds),
        max_time_limit: Duration::from_secs(limits.max_timeout_seconds),
        result_bytes: usize::try_from(limits.result_bytes).unwrap_or(usize::MAX),
    }
}

fn mistake_from(mistake: &SettingsMistakeError) -> SettingsError {
    SettingsError(mistake.to_string())
}

#[cfg(test)]
#[path = "functions_gateway_client_test.rs"]
mod functions_gateway_client_test;
