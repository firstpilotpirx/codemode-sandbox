//! A release of the runtime on a real HTTP server on this Mac, and a home folder to install it in.

use std::fmt::{self, Debug, Formatter};

use anyhow::Result;
use flate2::Compression;
use flate2::write::GzEncoder;
use scripts::{HomeFolder, HttpRuntimeClient, RuntimePinsRecord};
use sha2::{Digest, Sha256};
use tempfile::TempDir;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

pub(crate) const ARCHIVE: &str = "runtime.tar.gz";
pub(crate) const PROGRAM: &[u8] = b"the program";
pub(crate) const LIBRARY: &[u8] = b"the library";

pub(crate) struct Release {
    pub(crate) server: MockServer,
    pub(crate) home: TempDir,
    pub(crate) archive: Vec<u8>,
}

impl Release {
    pub(crate) async fn published() -> Result<Self> {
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

    pub(crate) fn folder(&self) -> Result<HomeFolder> {
        Ok(HomeFolder::new(self.home.path().join("h"), "1.0.0")?)
    }

    /// A client that knows the release file by this hash.
    pub(crate) fn client(&self, sha256: String) -> Result<HttpRuntimeClient> {
        let pins = RuntimePinsRecord {
            version: "1.0.0".to_owned(),
            url: format!("{}/{ARCHIVE}", self.server.uri()),
            sha256,
            image: "python@sha256:1".to_owned(),
            python: "3.14.11".to_owned(),
        };
        Ok(HttpRuntimeClient::new(self.folder()?, pins))
    }

    pub(crate) fn sha256(&self) -> String {
        hex::encode(Sha256::digest(&self.archive))
    }

    /// How often something was fetched.
    pub(crate) async fn requests(&self) -> Result<usize> {
        let requests = self.server.received_requests().await;
        Ok(requests.unwrap_or_default().len())
    }
}

impl Debug for Release {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Release")
            .field("home", &self.home)
            .finish_non_exhaustive()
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
