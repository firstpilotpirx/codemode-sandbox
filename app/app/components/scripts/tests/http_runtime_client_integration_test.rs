//! The download of the runtime, from a real HTTP server on this Mac.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use anyhow::Result;
use flate2::Compression;
use flate2::write::GzEncoder;
use scripts::{
    HomeFolder, HttpRuntimeClient, PreparationProgressService, PreparationStepEnum,
    RuntimeFilesError, RuntimePinsRecord, RuntimeService,
};
use sha2::{Digest, Sha256};
use tempfile::TempDir;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

const ARCHIVE: &str = "runtime.tar.gz";
const PROGRAM: &[u8] = b"the program";
const LIBRARY: &[u8] = b"the library";
const ONLY_OWNER: u32 = 0o700;
const MODE_BITS: u32 = 0o777;

/// Writes down what was fetched.
#[derive(Default)]
struct Watcher(Mutex<Vec<(u64, Option<u64>)>>);

impl PreparationProgressService for Watcher {
    fn started(&self, _step: PreparationStepEnum) {}
    fn fetched(&self, _step: PreparationStepEnum, bytes: u64, total: Option<u64>) {
        let mut heard = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        heard.push((bytes, total));
    }
    fn succeeded(&self, _step: PreparationStepEnum, _version: Option<&str>) {}
    fn failed(&self, _step: PreparationStepEnum) {}
}

struct Release {
    server: MockServer,
    home: TempDir,
    archive: Vec<u8>,
}

impl Release {
    async fn published() -> Result<Self> {
        let archive = archive()?;
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(format!("/{ARCHIVE}")))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(archive.clone()))
            .mount(&server)
            .await;
        Ok(Self {
            server,
            home: tempfile::tempdir_in("/tmp")?,
            archive,
        })
    }

    fn folder(&self) -> Result<HomeFolder> {
        Ok(HomeFolder::new(self.home.path().join("h"), "1.0.0")?)
    }

    fn client(&self, sha256: String) -> Result<HttpRuntimeClient> {
        let pins = RuntimePinsRecord {
            version: "1.0.0".to_owned(),
            url: format!("{}/{ARCHIVE}", self.server.uri()),
            sha256,
            image: "python@sha256:1".to_owned(),
            python: "3.14.11".to_owned(),
        };
        Ok(HttpRuntimeClient::new(self.folder()?, pins))
    }

    fn sha256(&self) -> String {
        hex::encode(Sha256::digest(&self.archive))
    }
}

fn archive() -> Result<Vec<u8>> {
    let mut archive = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::fast()));
    for (name, content) in [("msb", PROGRAM), ("libkrunfw.5.dylib", LIBRARY)] {
        let mut header = tar::Header::new_gnu();
        header.set_size(u64::try_from(content.len())?);
        header.set_mode(0o755);
        archive.append_data(&mut header, name, content)?;
    }
    Ok(archive.into_inner()?.finish()?)
}

fn mode_of(path: PathBuf) -> Result<u32> {
    Ok(fs::metadata(path)?.permissions().mode() & MODE_BITS)
}

#[tokio::test]
async fn a_known_file_is_unpacked_into_the_runtime_folder() {
    let release = Release::published().await.unwrap();
    let client = release.client(release.sha256()).unwrap();
    let watcher = Watcher::default();

    client.install(&watcher).await.unwrap();

    let runtime = release.folder().unwrap().runtime();
    assert_eq!(fs::read(runtime.join("bin/msb")).unwrap(), PROGRAM);
    assert_eq!(
        fs::read(runtime.join("lib/libkrunfw.5.dylib")).unwrap(),
        LIBRARY
    );
    assert_eq!(mode_of(release.home.path().join("h")).unwrap(), ONLY_OWNER);
    let size = u64::try_from(release.archive.len()).unwrap();
    assert_eq!(watcher.0.lock().unwrap().last(), Some(&(size, Some(size))));
}

#[tokio::test]
async fn a_changed_file_is_named_and_never_used() {
    let release = Release::published().await.unwrap();
    let known = "5dc0644162ea".to_owned();
    let client = release.client(known.clone()).unwrap();

    let outcome = client.install(&Watcher::default()).await;

    let expected = RuntimeFilesError::UnknownFile {
        file: ARCHIVE.to_owned(),
        expected: known,
        got: release.sha256(),
    };
    assert_eq!(outcome, Err(expected));
    let runtime = release.folder().unwrap().runtime();
    assert!(!runtime.join("bin/msb").exists());
    assert!(!client.is_ready().await);
}

#[tokio::test]
async fn nothing_of_a_download_is_left_but_the_runtime() {
    let release = Release::published().await.unwrap();
    let client = release.client(release.sha256()).unwrap();
    let versions = release.home.path().join("h/runtime");
    fs::create_dir_all(versions.join("staging")).unwrap();
    fs::write(versions.join("staging/msb"), "half a file").unwrap();

    client.install(&Watcher::default()).await.unwrap();

    assert!(!versions.join("staging").exists());
    assert_eq!(fs::read(versions.join("1.0.0/bin/msb")).unwrap(), PROGRAM);
}

#[tokio::test]
async fn a_finished_preparation_is_remembered_and_fetches_nothing() {
    let release = Release::published().await.unwrap();
    let client = release.client(release.sha256()).unwrap();
    let before = client.is_ready().await;
    client.install(&Watcher::default()).await.unwrap();
    client.mark_ready().await.unwrap();
    let requests = release.server.received_requests().await.unwrap().len();

    let next_start = release.client(release.sha256()).unwrap();

    assert!(!before);
    assert!(next_start.is_ready().await);
    assert_eq!(requests, 1);
    assert_eq!(
        release.server.received_requests().await.unwrap().len(),
        requests
    );
}

#[tokio::test]
async fn a_preparation_of_other_versions_does_not_count() {
    let release = Release::published().await.unwrap();
    let client = release.client(release.sha256()).unwrap();
    client.install(&Watcher::default()).await.unwrap();
    client.mark_ready().await.unwrap();

    let updated = release.client("another hash".to_owned()).unwrap();

    assert!(client.is_ready().await);
    assert!(!updated.is_ready().await);
}

#[tokio::test]
async fn a_file_that_is_not_there_is_named() {
    let release = Release::published().await.unwrap();
    release.server.reset().await;
    let client = release.client(release.sha256()).unwrap();

    let outcome = client.install(&Watcher::default()).await;

    assert!(matches!(
        outcome,
        Err(RuntimeFilesError::Download { ref file, ref reason })
            if file == ARCHIVE && reason.contains("404")
    ));
}

#[tokio::test]
async fn the_versions_are_named_for_the_user() {
    let release = Release::published().await.unwrap();

    let versions = Arc::new(release.client(release.sha256()).unwrap()).versions();

    assert_eq!(versions.runtime, "microsandbox 1.0.0");
    assert_eq!(versions.image, "Python 3.14.11");
}
