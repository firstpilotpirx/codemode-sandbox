//! Unit tests of the staging folder; the integration test of the client covers the unpacking.

use std::fs;

use super::StagingFolder;
use crate::adapters::secondary::runtime::home_folder::HomeFolder;

#[test]
fn the_folder_starts_empty_and_goes_with_its_value() {
    let home = tempfile::tempdir_in("/tmp").unwrap();
    let folder = HomeFolder::new(home.path().to_owned(), "1").unwrap();
    let left = folder.versions().join("staging/left");
    fs::create_dir_all(&left).unwrap();

    let staging = StagingFolder::open(&folder).unwrap();
    let is_empty = fs::read_dir(staging.path()).unwrap().next().is_none();
    let path = staging.path().to_owned();
    drop(staging);

    assert!(is_empty);
    assert!(!path.exists());
}

#[test]
fn a_file_that_is_no_archive_is_an_error() {
    let home = tempfile::tempdir_in("/tmp").unwrap();
    let folder = HomeFolder::new(home.path().to_owned(), "1").unwrap();
    let staging = StagingFolder::open(&folder).unwrap();
    let archive = staging.path().join("archive");
    fs::write(&archive, "no archive").unwrap();

    let outcome = staging.install(&archive, &folder.runtime());

    assert!(outcome.is_err());
    assert!(!folder.runtime().exists());
}
