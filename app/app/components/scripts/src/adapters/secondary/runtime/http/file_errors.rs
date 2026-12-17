//! Trouble with the files of the runtime.

use std::io;
use std::path::Path;

use crate::core::application::port_errors::RuntimeFilesError;

/// Names `path` in the error that work on it met.
pub(crate) fn storage(path: &Path) -> impl Fn(io::Error) -> RuntimeFilesError + use<> {
    let path = path.display().to_string();
    move |error| RuntimeFilesError::Storage {
        path: path.clone(),
        reason: error.to_string(),
    }
}

/// Does work on files aside, so that nothing else waits for the disk.
pub(crate) async fn on_disk<T: Send + 'static>(
    path: &Path,
    work: impl FnOnce() -> io::Result<T> + Send + 'static,
) -> Result<T, RuntimeFilesError> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(io::Error::from)
        .flatten()
        .map_err(storage(path))
}

#[cfg(test)]
#[path = "file_errors_test.rs"]
mod file_errors_test;
