//! Unit tests of the file errors.

use std::io;
use std::path::Path;

use super::{on_disk, storage};

#[test]
fn the_error_names_the_path_and_the_reason() {
    let error = storage(Path::new("/h/ready"))(io::Error::other("full"));

    assert_eq!(error.to_string(), "/h/ready could not be written: full");
}

#[tokio::test]
async fn work_aside_gives_its_value_or_its_error() {
    let value = on_disk(Path::new("/h"), || Ok(1)).await;
    let error = on_disk(Path::new("/h"), || Err::<(), _>(io::Error::other("full"))).await;

    assert_eq!(value, Ok(1));
    assert!(error.is_err());
}
