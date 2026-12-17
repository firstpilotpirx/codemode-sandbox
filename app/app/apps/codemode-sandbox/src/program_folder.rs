//! Where the program keeps its files.

use std::path::{Path, PathBuf};

const SETTINGS: &str = "settings.toml";

/// The program's own folder and the user's home folder, when one is known.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ProgramFolder {
    pub(crate) path: PathBuf,
    pub(crate) user_home: Option<PathBuf>,
}

impl ProgramFolder {
    pub(crate) fn settings(&self) -> PathBuf {
        self.path.join(SETTINGS)
    }

    /// The settings file as the user reads its place, with `~` for the user's home folder.
    pub(crate) fn shown_settings(&self) -> String {
        let settings = self.settings();
        below(&settings, self.user_home.as_deref()).map_or_else(
            || settings.display().to_string(),
            |rest| format!("~/{}", rest.display()),
        )
    }
}

fn below<'path>(path: &'path Path, folder: Option<&Path>) -> Option<&'path Path> {
    path.strip_prefix(folder?).ok()
}

#[cfg(test)]
#[path = "program_folder_test.rs"]
mod program_folder_test;
