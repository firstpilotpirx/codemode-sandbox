use std::{sync::Arc, time::Duration};

use super::{settings_repository::SettingsRepository, source_service::SourceService};
use crate::core::domain::{
    function_call_error::FunctionCallError,
    function_call_error_kind_enum::FunctionCallErrorKindEnum,
    function_call_value_object::FunctionCallValueObject,
    function_id_value_object::FunctionIdValueObject, json_text_value_object::JsonTextValueObject,
    settings_value_object::SettingsValueObject,
    source_settings_value_object::SourceSettingsValueObject,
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
        let settings = self.settings_for(&id).await?;
        self.sources.keep_only(&settings.sources).await;
        let source = source_of(&settings.sources, &id)?;
        let waiting_time = WaitingTimeValueObject::for_call(source.call_timeout, time_left);
        let call = FunctionCallValueObject {
            id,
            arguments,
            waiting_time,
        };
        self.sources.call(source, call).await
    }

    async fn settings_for(
        &self,
        id: &FunctionIdValueObject,
    ) -> Result<SettingsValueObject, FunctionCallError> {
        self.settings
            .read()
            .await
            .map_err(|mistake| FunctionCallError {
                kind: FunctionCallErrorKindEnum::Settings,
                function: id.to_string(),
                message: mistake.to_string(),
            })
    }
}

fn source_of<'settings>(
    sources: &'settings [SourceSettingsValueObject],
    id: &FunctionIdValueObject,
) -> Result<&'settings SourceSettingsValueObject, FunctionCallError> {
    sources
        .iter()
        .find(|source| id.source() == Some(source.name.as_str()))
        .ok_or_else(|| FunctionCallError {
            kind: FunctionCallErrorKindEnum::UnknownFunction,
            function: id.to_string(),
            message: "no connected source has this function".to_owned(),
        })
}

#[cfg(test)]
#[path = "call_function_use_case_test.rs"]
mod call_function_use_case_test;
