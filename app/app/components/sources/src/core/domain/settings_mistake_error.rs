/// A settings file the program cannot use. The text is ready to show.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct SettingsMistakeError(pub(crate) String);

#[cfg(test)]
#[path = "settings_mistake_error_test.rs"]
mod settings_mistake_error_test;
