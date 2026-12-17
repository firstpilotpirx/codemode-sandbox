//! A file that is hashed while it is written.

use std::fs::File;
use std::io::Write;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};

use crate::adapters::secondary::runtime::http::file_errors::storage;
use crate::core::application::port_errors::RuntimeFilesError;

/// What was written so far, and its hash.
pub(crate) struct HashedFile {
    path: PathBuf,
    file: File,
    hasher: Sha256,
    bytes: u64,
}

impl HashedFile {
    pub(crate) fn create(path: &Path) -> Result<Self, RuntimeFilesError> {
        Ok(Self {
            path: path.to_owned(),
            file: File::create(path).map_err(storage(path))?,
            hasher: Sha256::new(),
            bytes: 0,
        })
    }

    /// Adds the next piece and gives the length of the whole.
    pub(crate) fn add(&mut self, piece: &[u8]) -> Result<u64, RuntimeFilesError> {
        self.file.write_all(piece).map_err(storage(&self.path))?;
        self.hasher.update(piece);
        let length = u64::try_from(piece.len()).unwrap_or(u64::MAX);
        self.bytes = self.bytes.saturating_add(length);
        Ok(self.bytes)
    }

    /// The SHA-256 in hexadecimal letters.
    pub(crate) fn sha256(self) -> String {
        hex::encode(self.hasher.finalize())
    }
}

#[cfg(test)]
#[path = "hashed_file_test.rs"]
mod hashed_file_test;
