//! Unit tests of the program's folder.

use std::path::PathBuf;

use super::HomeFolder;

const LONGEST: usize = 92;

fn folder_of(bytes: usize) -> PathBuf {
    PathBuf::from(format!("/{}", "h".repeat(bytes - 1)))
}

#[test]
fn every_path_lies_in_the_folder() {
    let folder = HomeFolder::new(PathBuf::from("/h"), "0.8.5").unwrap();

    assert_eq!(folder.runtime(), PathBuf::from("/h/runtime/0.8.5"));
    assert_eq!(
        folder.ready_file(),
        PathBuf::from("/h/runtime/0.8.5/ready.toml")
    );
    assert_eq!(folder.socket(2), PathBuf::from("/h/run/2/s"));
}

#[test]
fn a_path_with_room_for_its_sockets_is_taken() {
    assert!(HomeFolder::new(folder_of(LONGEST), "0.8.5").is_ok());
}

#[test]
fn a_path_too_long_for_its_sockets_is_refused() {
    let error = HomeFolder::new(folder_of(LONGEST + 1), "0.8.5").unwrap_err();

    assert_eq!(error.most, LONGEST);
}
