//! Installing a microsandbox release into one `MSB_HOME`.

use std::fmt::Write as _;
use std::path::Path;
use std::process::Command;
use std::{fs, io};

use anyhow::{Context, Result, bail};
use sha2::{Digest, Sha256};

use crate::home::{self, Home};
use crate::process;

const ARCHIVE: &str = "microsandbox-darwin-aarch64.tar.gz";
const RELEASES: &str = "https://github.com/superradcompany/microsandbox/releases/download";

#[derive(Clone, Copy, Debug)]
pub struct Release {
    pub version: &'static str,
    pub sha256: &'static str,
}

pub const CURRENT: Release = Release {
    version: "0.8.5",
    sha256: "5dc0644162ea8793f9e6e37c5162315d7b727f0adbf4019147f7734d191fdbe9",
};

pub const PREVIOUS: Release = Release {
    version: "0.8.4",
    sha256: "2fb3b4ef8f7b5564f9558f2e93a647f3aee23ed20eb63558717bd0509ee8f569",
};

/// Download a release with `curl`, check its SHA-256 and unpack it into `home`.
/// With a wrong hash nothing is unpacked.
pub fn install(release: Release, home: &Home) -> Result<()> {
    let staging = home::root()?.join("dl");
    if staging.exists() {
        fs::remove_dir_all(&staging)?;
    }
    fs::create_dir_all(&staging)?;
    let result = fetch_and_unpack(release, home, &staging);
    fs::remove_dir_all(&staging)?;
    result
}

/// The version the installed `msb` reports.
pub fn installed_version(home: &Home) -> Result<String> {
    let output = process::run_ok(
        Command::new(home.msb())
            .arg("--version")
            .env("MSB_HOME", home.path()),
    )?;
    Ok(output.stdout.trim().to_owned())
}

fn fetch_and_unpack(release: Release, home: &Home, staging: &Path) -> Result<()> {
    let archive = staging.join(ARCHIVE);
    let url = format!("{RELEASES}/v{}/{ARCHIVE}", release.version);
    process::run_ok(
        Command::new("/usr/bin/curl")
            .args(["-fsSL", "--proto", "=https", "-o"])
            .arg(&archive)
            .arg(url),
    )?;
    let actual = sha256(&archive)?;
    if actual != release.sha256 {
        bail!("SHA-256 is {actual}, expected {}", release.sha256);
    }
    process::run_ok(
        Command::new("/usr/bin/tar")
            .arg("-xzf")
            .arg(&archive)
            .arg("-C")
            .arg(staging),
    )?;
    for target in [home.msb(), home.libkrunfw()] {
        let name = target.file_name().context("no file name")?;
        fs::create_dir_all(target.parent().context("no folder")?)?;
        fs::rename(staging.join(name), &target)
            .with_context(|| format!("move {}", target.display()))?;
    }
    Ok(())
}

fn sha256(path: &Path) -> Result<String> {
    let mut file = fs::File::open(path)?;
    let mut hasher = Sha256::new();
    io::copy(&mut file, &mut HashWriter(&mut hasher))?;
    Ok(hex(&hasher.finalize()))
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().fold(String::new(), |mut text, byte| {
        let _ = write!(text, "{byte:02x}");
        text
    })
}

struct HashWriter<'a>(&'a mut Sha256);

impl io::Write for HashWriter<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.update(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
