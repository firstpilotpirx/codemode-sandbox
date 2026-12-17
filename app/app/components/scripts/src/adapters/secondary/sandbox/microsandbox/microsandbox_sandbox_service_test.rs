//! Unit tests of the small decisions; the integration test covers real VMs.

use std::fs;

use ::microsandbox::MicrosandboxError;

use super::{allow_missing, remove_file};

#[test]
fn only_a_missing_vm_counts_as_removed() {
    let missing = MicrosandboxError::SandboxNotFound("cms-1".to_owned());
    let other = MicrosandboxError::Runtime("broken".to_owned());

    assert!(allow_missing(missing).is_ok());
    assert!(allow_missing(other).is_err());
}

#[test]
fn a_file_is_removed_whether_it_is_there_or_not() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("s");
    let text = path.display().to_string();
    fs::write(&path, "").unwrap();

    let outcomes = (remove_file(&text), remove_file(&text));

    assert!(outcomes.0.is_ok() && outcomes.1.is_ok());
    assert!(!path.exists());
}
