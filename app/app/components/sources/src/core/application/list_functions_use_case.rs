use std::sync::Arc;

use super::{settings_repository::SettingsRepository, source_service::SourceService};
use crate::core::domain::{
    settings_mistake_error::SettingsMistakeError,
    source_functions_value_object::SourceFunctionsValueObject,
};

/// Lists what every source of the settings offers.
pub(crate) struct ListFunctionsUseCase {
    settings: Arc<dyn SettingsRepository>,
    sources: Arc<dyn SourceService>,
}

impl ListFunctionsUseCase {
    pub(crate) fn new(
        settings: Arc<dyn SettingsRepository>,
        sources: Arc<dyn SourceService>,
    ) -> Self {
        Self { settings, sources }
    }

    pub(crate) async fn execute(
        &self,
    ) -> Result<Vec<SourceFunctionsValueObject>, SettingsMistakeError> {
        let settings = self.settings.read().await?;
        self.sources.keep_only(&settings.sources).await;
        Ok(self.sources.functions(&settings.sources).await)
    }
}

#[cfg(test)]
#[path = "list_functions_use_case_test.rs"]
mod list_functions_use_case_test;
