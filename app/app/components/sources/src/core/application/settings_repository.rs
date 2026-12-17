use async_trait::async_trait;

use crate::core::domain::{
    settings_mistake_error::SettingsMistakeError, settings_value_object::SettingsValueObject,
};

/// Where the user's settings are.
#[cfg_attr(test, mockall::automock)]
#[async_trait]
pub(crate) trait SettingsRepository: Send + Sync {
    /// Reads the settings as they are now; without a file, the usual ones.
    async fn read(&self) -> Result<SettingsValueObject, SettingsMistakeError>;
}
