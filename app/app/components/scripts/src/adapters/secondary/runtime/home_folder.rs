//! The program's own folder.

use std::fs::DirBuilder;
use std::io;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};

/// The bytes of a Unix socket path on macOS, the closing zero included.
const SOCKET_PATH_BYTES: usize = 104;
/// The highest slot a socket path must have room for.
pub(crate) const MAX_SLOT: u32 = 9999;
const RUNTIME: &str = "runtime";
const RUN: &str = "run";
const ONLY_OWNER: u32 = 0o700;

/// The folder's path leaves no room for the sockets in it.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the folder {path} has a path too long for the sockets in it; at most {most} bytes fit")]
pub struct HomeFolderTooLongError {
    pub path: String,
    pub most: usize,
}

/// Where the program keeps the runtime and the sockets of its VMs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HomeFolder {
    root: PathBuf,
    version: String,
}

impl HomeFolder {
    /// `version` is the one of the VM runtime: two versions never share a folder.
    ///
    /// # Errors
    /// The path is too long for a socket in the folder.
    pub fn new(root: PathBuf, version: &str) -> Result<Self, HomeFolderTooLongError> {
        let folder = Self {
            root,
            version: version.to_owned(),
        };
        let surplus = folder
            .longest_socket()
            .saturating_sub(SOCKET_PATH_BYTES - 1);
        if surplus > 0 {
            return Err(folder.too_long(surplus));
        }
        Ok(folder)
    }

    #[must_use]
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The folder of the library and the data it keeps.
    #[must_use]
    pub fn runtime(&self) -> PathBuf {
        self.versions().join(&self.version)
    }

    /// The folder of all versions of the library.
    pub(crate) fn versions(&self) -> PathBuf {
        self.root.join(RUNTIME)
    }

    /// The file that says the runtime is complete.
    #[must_use]
    pub fn ready_file(&self) -> PathBuf {
        self.runtime().join("ready.toml")
    }

    /// The folder of all slots.
    #[must_use]
    pub fn slots(&self) -> PathBuf {
        self.root.join(RUN)
    }

    #[must_use]
    pub fn slot(&self, number: u32) -> PathBuf {
        self.slots().join(number.to_string())
    }

    /// The socket the calls of the script in this slot arrive on.
    #[must_use]
    pub fn socket(&self, number: u32) -> PathBuf {
        self.slot(number).join("s")
    }

    /// Makes a folder in this one, for the user's eyes only.
    pub(crate) fn create(&self, folder: &Path) -> io::Result<()> {
        DirBuilder::new()
            .recursive(true)
            .mode(ONLY_OWNER)
            .create(self.root.join(folder))
    }

    fn longest_socket(&self) -> usize {
        self.socket(MAX_SLOT).as_os_str().len()
    }

    fn too_long(&self, surplus: usize) -> HomeFolderTooLongError {
        HomeFolderTooLongError {
            path: self.root.display().to_string(),
            most: self.root.as_os_str().len() - surplus,
        }
    }
}

#[cfg(test)]
#[path = "home_folder_test.rs"]
mod home_folder_test;
