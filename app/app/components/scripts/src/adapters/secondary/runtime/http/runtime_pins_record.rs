//! The exact runtime and image, as `runtime.toml` names them.

use serde::Deserialize;

use crate::core::application::port_errors::RuntimeFilesError;

const FILE_NAME: &str = "runtime.toml";
const BUILT_IN: &str = include_str!("runtime.toml");

/// What is fetched, from where, and how it is recognized.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RuntimePinsRecord {
    pub version: String,
    pub url: String,
    pub sha256: String,
    /// The image with its digest.
    pub image: String,
    /// The version of Python in the image.
    pub python: String,
}

impl RuntimePinsRecord {
    /// The values compiled into the program.
    ///
    /// # Errors
    /// The compiled-in file is damaged.
    pub fn built_in() -> Result<Self, RuntimeFilesError> {
        toml_edit::de::from_str(BUILT_IN).map_err(|error| damaged(&error))
    }

    /// The name of the file behind the address.
    #[must_use]
    pub fn archive_name(&self) -> &str {
        self.url
            .rsplit_once('/')
            .map_or(self.url.as_str(), last_part)
    }

    /// The text that records a finished preparation of these versions.
    #[must_use]
    pub fn ready_text(&self) -> String {
        format!("sha256 = \"{}\"\nimage = \"{}\"\n", self.sha256, self.image)
    }
}

const fn last_part<'a>(parts: (&'a str, &'a str)) -> &'a str {
    parts.1
}

fn damaged(error: &toml_edit::de::Error) -> RuntimeFilesError {
    RuntimeFilesError::Storage {
        path: FILE_NAME.to_owned(),
        reason: error.to_string(),
    }
}

#[cfg(test)]
#[path = "runtime_pins_record_test.rs"]
mod runtime_pins_record_test;
