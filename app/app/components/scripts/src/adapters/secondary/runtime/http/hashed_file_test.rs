//! Unit tests of the hashed file.

use std::fs;

use super::HashedFile;

const SHA256_OF_ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

#[test]
fn the_pieces_are_kept_counted_and_hashed_as_one() {
    let folder = tempfile::tempdir().unwrap();
    let path = folder.path().join("file");
    let mut file = HashedFile::create(&path).unwrap();

    let lengths = (file.add(b"ab").unwrap(), file.add(b"c").unwrap());

    assert_eq!(lengths, (2, 3));
    assert_eq!(file.sha256(), SHA256_OF_ABC);
    assert_eq!(fs::read(path).unwrap(), b"abc");
}
