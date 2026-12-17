use std::{fmt, sync::Arc, time::Duration};

use super::{function_list_response::FunctionListResponse, limits_response::LimitsResponse};
use crate::core::{
    application::{
        call_function_use_case::CallFunctionUseCase, close_sources_use_case::CloseSourcesUseCase,
        list_functions_use_case::ListFunctionsUseCase, read_limits_use_case::ReadLimitsUseCase,
    },
    domain::{
        function_call_error::FunctionCallError, function_id_value_object::FunctionIdValueObject,
        json_text_value_object::JsonTextValueObject, settings_mistake_error::SettingsMistakeError,
    },
};

/// The way other components reach the sources. A clone reaches the same ones.
#[derive(Clone)]
pub struct SourcesGateway {
    use_cases: Arc<UseCases>,
}

struct UseCases {
    read_limits: ReadLimitsUseCase,
    list_functions: ListFunctionsUseCase,
    call_function: CallFunctionUseCase,
    close_sources: CloseSourcesUseCase,
}

impl SourcesGateway {
    pub(crate) fn new(
        read_limits: ReadLimitsUseCase,
        list_functions: ListFunctionsUseCase,
        call_function: CallFunctionUseCase,
        close_sources: CloseSourcesUseCase,
    ) -> Self {
        let use_cases = UseCases {
            read_limits,
            list_functions,
            call_function,
            close_sources,
        };
        Self {
            use_cases: Arc::new(use_cases),
        }
    }

    /// Reads the limits of a script from the settings as they are now.
    ///
    /// # Errors
    ///
    /// When the settings file holds a mistake.
    pub async fn read_limits(&self) -> Result<LimitsResponse, SettingsMistakeError> {
        let limits = self.use_cases.read_limits.execute().await?;
        Ok(limits.into())
    }

    /// Lists the functions of every source, starting those that do not run yet.
    ///
    /// # Errors
    ///
    /// When the settings file holds a mistake. A source that does not start is part of the list.
    pub async fn list_functions(&self) -> Result<FunctionListResponse, SettingsMistakeError> {
        let sources = self.use_cases.list_functions.execute().await?;
        Ok(FunctionListResponse::from_sources(sources))
    }

    /// Calls the function `id` with `arguments`, a JSON object as text, and returns the answer as
    /// JSON text. `time_left` is what remains of the script's own limit.
    ///
    /// # Errors
    ///
    /// When there is no answer; [`FunctionCallError::kind`] says why.
    pub async fn call_function(
        &self,
        id: &str,
        arguments: &str,
        time_left: Duration,
    ) -> Result<String, FunctionCallError> {
        let id = FunctionIdValueObject::from(id.to_owned());
        let arguments = JsonTextValueObject::from_checked(arguments.to_owned());
        let answer = self
            .use_cases
            .call_function
            .execute(id, arguments, time_left)
            .await?;
        Ok(answer.into_text())
    }

    /// Ends every source. After this none starts again.
    pub async fn close(&self) {
        self.use_cases.close_sources.execute().await;
    }
}

impl fmt::Debug for SourcesGateway {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SourcesGateway")
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
#[path = "sources_gateway_test.rs"]
mod sources_gateway_test;
