//! The runtime from its release file.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use async_trait::async_trait;

use crate::adapters::secondary::runtime::home_folder::HomeFolder;
use crate::adapters::secondary::runtime::http::archive_download::ArchiveDownload;
use crate::adapters::secondary::runtime::http::file_errors::on_disk;
use crate::adapters::secondary::runtime::http::runtime_pins_record::RuntimePinsRecord;
use crate::adapters::secondary::runtime::http::staging_folder::StagingFolder;
use crate::core::application::port_errors::RuntimeFilesError;
use crate::core::application::preparation_progress_service::PreparationProgressService;
use crate::core::application::runtime_service::RuntimeService;
use crate::core::domain::preparation_step_enum::RuntimeVersionsValueObject;

/// Downloads the pinned runtime into the program's folder.
#[derive(Debug)]
pub struct HttpRuntimeClient {
    folder: HomeFolder,
    pins: RuntimePinsRecord,
}

impl HttpRuntimeClient {
    #[must_use]
    pub const fn new(folder: HomeFolder, pins: RuntimePinsRecord) -> Self {
        Self { folder, pins }
    }

    async fn stage(&self) -> Result<StagingFolder, RuntimeFilesError> {
        let folder = self.folder.clone();
        on_disk(self.folder.root(), move || StagingFolder::open(&folder)).await
    }

    async fn put_in_place(
        &self,
        staging: StagingFolder,
        archive: PathBuf,
    ) -> Result<(), RuntimeFilesError> {
        let runtime = self.folder.runtime();
        let target = runtime.clone();
        on_disk(&runtime, move || staging.install(&archive, &target)).await
    }

    /// Downloads into `archive` and lets only the known file pass.
    async fn fetch(
        &self,
        archive: &Path,
        progress: &dyn PreparationProgressService,
    ) -> Result<(), RuntimeFilesError> {
        let download = ArchiveDownload {
            name: self.pins.archive_name(),
            url: &self.pins.url,
            progress,
        };
        let got = download.save_to(archive).await?;
        self.require_known(got)
    }

    fn require_known(&self, got: String) -> Result<(), RuntimeFilesError> {
        if got == self.pins.sha256 {
            return Ok(());
        }
        Err(RuntimeFilesError::UnknownFile {
            file: self.pins.archive_name().to_owned(),
            expected: self.pins.sha256.clone(),
            got,
        })
    }
}

#[async_trait]
impl RuntimeService for HttpRuntimeClient {
    async fn is_ready(&self) -> bool {
        let recorded = tokio::fs::read_to_string(self.folder.ready_file()).await;
        recorded.is_ok_and(|text| text == self.pins.ready_text())
    }

    fn versions(&self) -> RuntimeVersionsValueObject {
        RuntimeVersionsValueObject {
            runtime: format!("microsandbox {}", self.pins.version),
            image: format!("Python {}", self.pins.python),
        }
    }

    async fn install(
        &self,
        progress: &dyn PreparationProgressService,
    ) -> Result<(), RuntimeFilesError> {
        let staging = self.stage().await?;
        let archive = staging.path().join(self.pins.archive_name());
        self.fetch(&archive, progress).await?;
        self.put_in_place(staging, archive).await
    }

    async fn mark_ready(&self) -> Result<(), RuntimeFilesError> {
        let ready = self.folder.ready_file();
        let text = self.pins.ready_text();
        let target = ready.clone();
        on_disk(&ready, move || replace(&target, &text)).await
    }
}

/// Writes the whole file or nothing of it.
fn replace(target: &PathBuf, text: &str) -> io::Result<()> {
    let draft = target.with_extension("new");
    fs::write(&draft, text)?;
    fs::rename(draft, target)
}

#[cfg(test)]
#[path = "http_runtime_client_test.rs"]
mod http_runtime_client_test;
