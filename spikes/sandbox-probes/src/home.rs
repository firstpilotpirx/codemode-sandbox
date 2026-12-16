//! The probes' own folders, all under `~/.codemode-sandbox-probe`.

use std::path::{Path, PathBuf};
use std::{env, fs, io};

use anyhow::{Context, Result};

const ROOT: &str = ".codemode-sandbox-probe";
/// The data folder microsandbox uses by default; the probes must never touch it.
const DEFAULT_MSB_HOME: &str = ".microsandbox";
const MSB_LIBRARY: &str = "libkrunfw.5.dylib";

/// One `MSB_HOME` with its own runtime in `bin/` and `lib/`.
#[derive(Clone, Debug)]
pub struct Home(PathBuf);

impl Home {
    /// The folder every probe but `download` uses. Names stay short: macOS
    /// allows 104 bytes for a socket path.
    pub fn main() -> Result<Self> {
        Self::named("m")
    }

    pub fn named(name: &str) -> Result<Self> {
        Ok(Self(root()?.join(name)))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }

    pub fn msb(&self) -> PathBuf {
        self.0.join("bin/msb")
    }

    pub fn libkrunfw(&self) -> PathBuf {
        self.0.join("lib").join(MSB_LIBRARY)
    }

    pub fn is_empty(&self) -> Result<bool> {
        match fs::read_dir(&self.0) {
            Ok(mut entries) => Ok(entries.next().is_none()),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(true),
            Err(error) => Err(error.into()),
        }
    }

    /// Delete the folder. Call only after every VM in it is gone.
    pub fn remove(&self) -> Result<()> {
        match fs::remove_dir_all(&self.0) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                Err(error).with_context(|| format!("remove {}", self.0.display()))
            }
            _ => Ok(()),
        }
    }
}

pub fn user_home() -> Result<PathBuf> {
    env::home_dir().context("no home folder")
}

pub fn root() -> Result<PathBuf> {
    Ok(user_home()?.join(ROOT))
}

pub fn default_msb_home() -> Result<PathBuf> {
    Ok(user_home()?.join(DEFAULT_MSB_HOME))
}

/// Replace the home folder with `~`, so no output names the user.
pub fn redact(text: &str) -> String {
    user_home().map_or_else(
        |_| text.to_owned(),
        |home| text.replace(&*home.to_string_lossy(), "~"),
    )
}
