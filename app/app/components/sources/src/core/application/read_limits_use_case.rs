use std::sync::Arc;

use super::settings_repository::SettingsRepository;
use crate::core::domain::{
    limits_value_object::LimitsValueObject, settings_mistake_error::SettingsMistakeError,
};

/// Tells how long a script may run and how much it may print.
pub(crate) struct ReadLimitsUseCase {
    settings: Arc<dyn SettingsRepository>,
}

impl ReadLimitsUseCase {
    pub(crate) fn new(settings: Arc<dyn SettingsRepository>) -> Self {
        Self { settings }
    }

    pub(crate) async fn execute(&self) -> Result<LimitsValueObject, SettingsMistakeError> {
        Ok(self.settings.read().await?.limits)
    }
}

#[cfg(test)]
#[path = "read_limits_use_case_test.rs"]
mod read_limits_use_case_test;
