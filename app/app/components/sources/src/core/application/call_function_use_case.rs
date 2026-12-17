use std::{sync::Arc, time::Duration};

use super::{settings_repository::SettingsRepository, source_service::SourceService};
use crate::core::domain::{
    function_call_error::FunctionCallError,
    function_call_error_kind_enum::FunctionCallErrorKindEnum,
    function_call_value_object::FunctionCallValueObject,
    function_id_value_object::FunctionIdValueObject, json_text_value_object::JsonTextValueObject,
    waiting_time_value_object::WaitingTimeValueObject,
};

/// Passes one call of a script to the source the function belongs to.
pub(crate) struct CallFunctionUseCase {
    settings: Arc<dyn SettingsRepository>,
    sources: Arc<dyn SourceService>,
}

impl CallFunctionUseCase {
    pub(crate) fn new(
        settings: Arc<dyn SettingsRepository>,
        sources: Arc<dyn SourceService>,
    ) -> Self {
        Self { settings, sources }
    }

    pub(crate) async fn execute(
        &self,
        id: FunctionIdValueObject,
        arguments: JsonTextValueObject,
        time_left: Duration,
    ) -> Result<JsonTextValueObject, FunctionCallError> {
        let failed = |kind, message| FunctionCallError {
            kind,
            function: id.to_string(),
            message,
        };
        let settings =
            self.settings.read().await.map_err(|mistake| {
                failed(FunctionCallErrorKindEnum::Settings, mistake.to_string())
            })?;
        self.sources.keep_only(&settings.sources).await;
        let source = settings
            .sources
            .iter()
            .find(|source| id.source() == Some(source.name.as_str()))
            .ok_or_else(|| {
                let message = "no connected source has this function".to_owned();
                failed(FunctionCallErrorKindEnum::UnknownFunction, message)
            })?;
        let waiting_time = WaitingTimeValueObject::for_call(source.call_timeout, time_left);
        let call = FunctionCallValueObject {
            id,
            arguments,
            waiting_time,
        };
        self.sources.call(source, call).await
    }
}

#[cfg(test)]
#[path = "call_function_use_case_test.rs"]
mod call_function_use_case_test;
