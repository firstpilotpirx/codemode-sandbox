//! Unit tests of the compiled-in versions.

use super::RuntimePinsRecord;

const SHA256_LETTERS: usize = 64;

#[test]
fn the_built_in_file_names_the_pinned_versions() {
    let pins = RuntimePinsRecord::built_in().unwrap();

    assert_eq!(pins.version, "0.8.5");
    assert_eq!(pins.python, "3.14.11");
    assert_eq!(pins.archive_name(), "microsandbox-darwin-aarch64.tar.gz");
    assert_eq!(pins.sha256.len(), SHA256_LETTERS);
}

#[test]
fn the_record_of_readiness_changes_with_the_hash_and_the_image() {
    let pins = RuntimePinsRecord::built_in().unwrap();
    let other_hash = RuntimePinsRecord {
        sha256: "0".to_owned(),
        ..pins.clone()
    };
    let other_image = RuntimePinsRecord {
        image: "other".to_owned(),
        ..pins.clone()
    };

    assert_ne!(pins.ready_text(), other_hash.ready_text());
    assert_ne!(pins.ready_text(), other_image.ready_text());
}
