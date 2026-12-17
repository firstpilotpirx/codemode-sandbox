use std::{
    io::{self, ErrorKind},
    path::{Path, PathBuf},
};

use async_trait::async_trait;
use tokio::fs;

use super::settings_mapper::{SettingsTextMistake, settings_from};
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
        let shown_path = below_home(&path, home).map_or_else(
            || path.display().to_string(),
            |rest| format!("~/{}", rest.display()),
        );
        Self { path, shown_path }
    }

    fn settings_in(&self, text: &str) -> Result<SettingsValueObject, SettingsMistakeError> {
        settings_from(text).map_err(|found| self.mistake(&found))
    }

    /// Without a file the usual settings hold.
    fn without_text(&self, error: &io::Error) -> Result<SettingsValueObject, SettingsMistakeError> {
        if error.kind() == ErrorKind::NotFound {
            return Ok(SettingsValueObject::default());
        }
        let mistake = format!("{}: cannot read it: {error}", self.shown_path);
        Err(SettingsMistakeError(mistake))
    }

    fn mistake(&self, found: &SettingsTextMistake) -> SettingsMistakeError {
        let line = found
            .line
            .map(|line| format!(", line {line}"))
            .unwrap_or_default();
        SettingsMistakeError(format!("{}{line}: {}", self.shown_path, found.problem))
    }
}

#[async_trait]
impl SettingsRepository for TomlSettingsRepository {
    async fn read(&self) -> Result<SettingsValueObject, SettingsMistakeError> {
        match fs::read_to_string(&self.path).await {
            Ok(text) => self.settings_in(&text),
            Err(error) => self.without_text(&error),
        }
    }
}

fn below_home<'path>(path: &'path Path, home: Option<&Path>) -> Option<&'path Path> {
    path.strip_prefix(home?).ok()
}

#[cfg(test)]
#[path = "toml_settings_repository_test.rs"]
mod toml_settings_repository_test;
