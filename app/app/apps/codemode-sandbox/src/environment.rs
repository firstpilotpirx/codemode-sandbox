//! What the program learns from its variables.

use std::collections::BTreeMap;
use std::env;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

use anyhow::Context;

use crate::program_folder::ProgramFolder;

const FOLDER_VARIABLE: &str = "CODEMODE_SANDBOX_HOME";
const USUAL_FOLDER: &str = ".codemode-sandbox";

/// The variables of the program, by name.
pub(crate) struct Environment {
    pub(crate) variables: BTreeMap<String, String>,
}

impl Environment {
    /// Reads the variables; one that is no text is left out.
    pub(crate) fn read() -> Self {
        Self {
            variables: env::vars_os().filter_map(text_of).collect(),
        }
    }

    /// The program's own folder.
    ///
    /// # Errors
    /// No variable names one.
    pub(crate) fn folder(&self) -> anyhow::Result<ProgramFolder> {
        let user_home = self.path("HOME");
        let path = self
            .path(FOLDER_VARIABLE)
            .or_else(|| usual_folder(user_home.as_deref()))
            .context("no folder for the program's files: HOME is not set")?;
        Ok(ProgramFolder { path, user_home })
    }

    /// The path a variable holds; an empty one counts as not set.
    fn path(&self, name: &str) -> Option<PathBuf> {
        let value = self.variables.get(name)?;
        (!value.is_empty()).then(|| PathBuf::from(value))
    }
}

fn usual_folder(user_home: Option<&Path>) -> Option<PathBuf> {
    Some(user_home?.join(USUAL_FOLDER))
}

fn text_of((name, value): (OsString, OsString)) -> Option<(String, String)> {
    name.into_string().ok().zip(value.into_string().ok())
}

#[cfg(test)]
#[path = "environment_test.rs"]
mod environment_test;
