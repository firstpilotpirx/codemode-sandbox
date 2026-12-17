use std::{
    io::ErrorKind,
    path::{Path, PathBuf},
};

use async_trait::async_trait;
use tokio::fs;

use super::settings_mapper::settings_from;
use crate::core::{
    application::settings_repository::SettingsRepository,
    domain::{
        settings_mistake_error::SettingsMistakeError, settings_value_object::SettingsValueObject,
    },
};

/// Reads the settings from a TOML file.
pub(crate) struct TomlSettingsRepository {
    path: PathBuf,
    shown_path: String,
}

impl TomlSettingsRepository {
    /// A path below `home` is shown with `~`.
    pub(crate) fn new(path: PathBuf, home: Option<&Path>) -> Self {
        let below_home = home.and_then(|home| path.strip_prefix(home).ok());
        let shown_path = match below_home {
            Some(rest) => format!("~/{}", rest.display()),
            None => path.display().to_string(),
        };
        Self { path, shown_path }
    }
}

#[async_trait]
impl SettingsRepository for TomlSettingsRepository {
    async fn read(&self) -> Result<SettingsValueObject, SettingsMistakeError> {
        let text = match fs::read_to_string(&self.path).await {
            Ok(text) => text,
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return Ok(SettingsValueObject::default());
            }
            Err(error) => {
                let mistake = format!("{}: cannot read it: {error}", self.shown_path);
                return Err(SettingsMistakeError(mistake));
            }
        };
        settings_from(&text).map_err(|mistake| {
            let line = mistake
                .line
                .map(|line| format!(", line {line}"))
                .unwrap_or_default();
            SettingsMistakeError(format!("{}{line}: {}", self.shown_path, mistake.problem))
        })
    }
}

#[cfg(test)]
#[path = "toml_settings_repository_test.rs"]
mod toml_settings_repository_test;
