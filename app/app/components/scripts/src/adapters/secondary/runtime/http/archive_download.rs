//! One download, reported while it goes on.

use std::path::Path;
use std::time::Duration;

use reqwest::{Client, Response};

use crate::adapters::secondary::runtime::http::hashed_file::HashedFile;
use crate::core::application::port_errors::RuntimeFilesError;
use crate::core::application::preparation_progress_service::PreparationProgressService;
use crate::core::domain::preparation_step_enum::PreparationStepEnum;

/// A server silent for this long has gone.
const SILENCE: Duration = Duration::from_secs(60);

/// A file to fetch.
pub(crate) struct ArchiveDownload<'a> {
    pub(crate) name: &'a str,
    pub(crate) url: &'a str,
    pub(crate) progress: &'a dyn PreparationProgressService,
}

impl ArchiveDownload<'_> {
    /// Saves the file and gives its SHA-256.
    pub(crate) async fn save_to(&self, path: &Path) -> Result<String, RuntimeFilesError> {
        let response = self.start().await?;
        self.copy(response, HashedFile::create(path)?).await
    }

    async fn start(&self) -> Result<Response, RuntimeFilesError> {
        self.request().await.map_err(|error| self.failed(&error))
    }

    async fn request(&self) -> reqwest::Result<Response> {
        let client = Client::builder()
            .connect_timeout(SILENCE)
            .read_timeout(SILENCE)
            .build()?;
        client.get(self.url).send().await?.error_for_status()
    }

    async fn copy(
        &self,
        mut response: Response,
        mut file: HashedFile,
    ) -> Result<String, RuntimeFilesError> {
        let total = response.content_length();
        while let Some(bytes) = self.copy_piece(&mut response, &mut file).await.transpose() {
            self.progress
                .fetched(PreparationStepEnum::VmRuntime, bytes?, total);
        }
        Ok(file.sha256())
    }

    /// Gives the length so far, or nothing at the end.
    async fn copy_piece(
        &self,
        response: &mut Response,
        file: &mut HashedFile,
    ) -> Result<Option<u64>, RuntimeFilesError> {
        let Some(piece) = self.next_piece(response).await? else {
            return Ok(None);
        };
        file.add(piece.as_ref()).map(Some)
    }

    async fn next_piece(
        &self,
        response: &mut Response,
    ) -> Result<Option<impl AsRef<[u8]> + use<>>, RuntimeFilesError> {
        response.chunk().await.map_err(|error| self.failed(&error))
    }

    fn failed(&self, error: &reqwest::Error) -> RuntimeFilesError {
        RuntimeFilesError::Download {
            file: self.name.to_owned(),
            reason: error.to_string(),
        }
    }
}

#[cfg(test)]
#[path = "archive_download_test.rs"]
mod archive_download_test;
