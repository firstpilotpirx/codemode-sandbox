//! Unit tests of the download; the integration test of the client covers a real server.

use std::path::Path;

use super::ArchiveDownload;
use crate::core::application::port_errors::RuntimeFilesError;
use crate::core::application::preparation_progress_service::PreparationProgressService;
use crate::core::domain::preparation_step_enum::PreparationStepEnum;

struct Silent;

impl PreparationProgressService for Silent {
    fn fetched(&self, _: PreparationStepEnum, _: u64, _: Option<u64>) {}
    fn succeeded(&self, _: PreparationStepEnum, _: Option<&str>) {}
    fn failed(&self, _: PreparationStepEnum) {}
    fn started(&self, _: PreparationStepEnum) {}
}

#[tokio::test]
async fn an_address_that_is_none_fails_and_names_the_file() {
    let download = ArchiveDownload {
        name: "runtime.tar.gz",
        url: "nowhere",
        progress: &Silent,
    };

    let outcome = download.save_to(Path::new("/nowhere")).await;

    assert!(matches!(
        outcome,
        Err(RuntimeFilesError::Download { ref file, .. }) if file == "runtime.tar.gz"
    ));
}
