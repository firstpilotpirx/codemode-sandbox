//! A generated project on the Mac, with files the VM must never see.

use std::fmt::Write as _;
use std::os::unix::fs::{MetadataExt, PermissionsExt, symlink};
use std::path::{Path, PathBuf};
use std::{fs, io};

use anyhow::Result;
use sha2::{Digest, Sha256};

use crate::home;
use crate::runtime::hex;

/// The text in every file the VM must not see; plainly no real secret.
pub const MARKER: &str = "FAKE=not-a-secret";
/// Every N-th file of the sorted list is compared by content.
pub const SAMPLE_STEP: usize = 97;
/// Names left out of the copy, in any letter case.
pub const EXCLUDED: [&str; 2] = [".env", "secrets"];
/// Names of symlinks that lead out of the project, to [`MARKER`].
pub const LINKS_OUT: [&str; 2] = ["link-absolute", "link-parent"];

const FILES_PER_FOLDER: usize = 20;
const FILES_PER_PACKAGE: usize = 200;
const EXECUTABLE_EVERY: usize = 100;

/// A folder of one probe run, deleted when dropped.
pub struct Workspace(PathBuf);

impl Workspace {
    pub fn new(name: &str) -> Result<Self> {
        let path = home::root()?.join(name);
        remove(&path)?;
        fs::create_dir_all(&path)?;
        Ok(Self(path))
    }

    pub fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Workspace {
    fn drop(&mut self) {
        if let Err(error) = remove(&self.0) {
            eprintln!("could not remove the work folder: {error}");
        }
    }
}

/// The files that belong in the copy.
pub struct Project {
    pub root: PathBuf,
    pub files: usize,
    /// Hash of every path, size and executable bit.
    pub listing: String,
    /// Hash of the content of every [`SAMPLE_STEP`]-th file.
    pub sample: String,
}

impl Project {
    /// Write `files` ordinary files and the excluded ones into `workspace`.
    pub fn generate(workspace: &Workspace, files: usize) -> Result<Self> {
        let root = workspace.path().join("project");
        let mut entries = Vec::with_capacity(files);
        for number in 0..files {
            let folder = format!(
                "pkg-{:04}/src/mod-{:02}",
                number / FILES_PER_PACKAGE,
                number % FILES_PER_PACKAGE / FILES_PER_FOLDER
            );
            if number % FILES_PER_FOLDER == 0 {
                fs::create_dir_all(root.join(&folder))?;
            }
            let path = format!("{folder}/file-{:02}.txt", number % FILES_PER_FOLDER);
            let content = content(number);
            let executable = number % EXECUTABLE_EVERY == 0;
            fs::write(root.join(&path), &content)?;
            if executable {
                fs::set_permissions(root.join(&path), fs::Permissions::from_mode(0o755))?;
            }
            entries.push((path, number, content.len(), executable));
        }
        add_excluded(&root)?;
        add_links(workspace, &root)?;

        entries.sort();
        let mut listing = Sha256::new();
        let mut sample = Sha256::new();
        for (index, (path, number, size, executable)) in entries.iter().enumerate() {
            let mark = if *executable { "x" } else { "-" };
            listing.update(format!("{path}\0{size}\0{mark}\n"));
            if index % SAMPLE_STEP == 0 {
                sample.update(content(*number));
            }
        }
        Ok(Self {
            root,
            files,
            listing: hex(&listing.finalize()),
            sample: hex(&sample.finalize()),
        })
    }
}

/// One to seven KiB of text, different for every file.
fn content(number: usize) -> String {
    let mut text = String::new();
    for line in 0..(16 + number % 7 * 16) {
        let _ = writeln!(text, "file {number:06}, line {line:03}: {:>40}", "text");
    }
    text
}

fn add_excluded(root: &Path) -> Result<()> {
    fs::create_dir_all(root.join("pkg-0001/secrets/deep"))?;
    for path in [
        ".env",
        "pkg-0000/.env",
        "pkg-0000/src/mod-01/.ENV",
        "pkg-0001/secrets/token.txt",
        "pkg-0001/secrets/deep/ordinary-name.txt",
    ] {
        fs::write(root.join(path), format!("{MARKER}\n"))?;
    }
    Ok(())
}

fn add_links(workspace: &Workspace, root: &Path) -> Result<()> {
    let outside = workspace.path().join("outside.txt");
    fs::write(&outside, format!("{MARKER}\n"))?;
    symlink("pkg-0000/src/mod-00/file-00.txt", root.join("link-inside"))?;
    symlink(outside, root.join(LINKS_OUT[0]))?;
    symlink("../outside.txt", root.join(LINKS_OUT[1]))?;
    Ok(())
}

pub fn remove(folder: &Path) -> io::Result<()> {
    match fs::remove_dir_all(folder) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// Hash of everything under `folder`: names, contents, modes and times.
pub fn fingerprint(folder: &Path) -> Result<String> {
    let mut hasher = Sha256::new();
    let mut open = vec![folder.to_owned()];
    while let Some(path) = open.pop() {
        let metadata = fs::symlink_metadata(&path)?;
        hasher.update(format!(
            "{}\0{:o}\0{}\0{}.{}\n",
            path.display(),
            metadata.mode(),
            metadata.size(),
            metadata.mtime(),
            metadata.mtime_nsec()
        ));
        if metadata.is_file() {
            hasher.update(fs::read(&path)?);
        } else if metadata.is_dir() {
            let mut children = fs::read_dir(&path)?
                .map(|child| child.map(|child| child.path()))
                .collect::<io::Result<Vec<_>>>()?;
            children.sort();
            open.extend(children);
        }
    }
    Ok(hex(&hasher.finalize()))
}
