//! Where a download waits until it is known to be good.

use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

use flate2::read::GzDecoder;
use tar::Archive;

use crate::adapters::secondary::runtime::home_folder::HomeFolder;

/// The files a runtime is made of, and the folder each belongs in.
const PARTS: [(&str, &str); 2] = [("msb", "bin"), ("libkrunfw.5.dylib", "lib")];

/// An empty folder that goes with its value; one program at a time has it.
#[derive(Debug)]
pub(crate) struct StagingFolder {
    path: PathBuf,
    _lock: File,
}

impl StagingFolder {
    /// Waits for another program that prepares, then clears what a killed one left.
    pub(crate) fn open(home: &HomeFolder) -> io::Result<Self> {
        let lock = lock_of(home)?;
        let path = home.versions().join("staging");
        renew(&path)?;
        Ok(Self { path, _lock: lock })
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    /// Unpacks `archive` here and moves the runtime into its folder.
    pub(crate) fn install(&self, archive: &Path, runtime: &Path) -> io::Result<()> {
        self.unpack(archive)?;
        PARTS
            .iter()
            .try_for_each(|(file, folder)| self.move_into(file, &runtime.join(folder)))
    }

    fn unpack(&self, archive: &Path) -> io::Result<()> {
        Archive::new(GzDecoder::new(File::open(archive)?)).unpack(&self.path)
    }

    fn move_into(&self, file: &str, folder: &Path) -> io::Result<()> {
        fs::create_dir_all(folder)?;
        fs::rename(self.path.join(file), folder.join(file))
    }
}

impl Drop for StagingFolder {
    fn drop(&mut self) {
        if let Err(error) = fs::remove_dir_all(&self.path) {
            log::warn!("{} stays: {error}", self.path.display());
        }
    }
}

fn lock_of(home: &HomeFolder) -> io::Result<File> {
    home.create(&home.versions())?;
    lock_file(&home.versions().join("lock"))
}

/// Waits until nobody else has the file.
fn lock_file(path: &Path) -> io::Result<File> {
    let file = File::create(path)?;
    file.lock()?;
    Ok(file)
}

fn renew(path: &Path) -> io::Result<()> {
    if path.exists() {
        fs::remove_dir_all(path)?;
    }
    fs::create_dir(path)
}

#[cfg(test)]
#[path = "staging_folder_test.rs"]
mod staging_folder_test;
