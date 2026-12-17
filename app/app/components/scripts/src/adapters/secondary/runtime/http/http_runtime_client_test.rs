//! Unit tests of the record; the integration test covers the download.

use std::fs;

use super::replace;

#[test]
fn a_record_is_replaced_as_a_whole() {
    let folder = tempfile::tempdir().unwrap();
    let target = folder.path().join("ready.toml");
    fs::write(&target, "old and longer").unwrap();

    replace(&target, "new").unwrap();

    assert_eq!(fs::read_to_string(&target).unwrap(), "new");
    assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 1);
}
