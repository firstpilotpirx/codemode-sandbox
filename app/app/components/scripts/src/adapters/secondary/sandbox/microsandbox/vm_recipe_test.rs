//! Unit tests of the recipe; the integration test of the service proves the VM it makes.

use super::{RUNNER, SDK, SDK_TEXT};

#[test]
fn the_runner_finds_the_sdk_beside_it() {
    let folder = |path: &str| path.rsplit_once('/').unwrap().0.to_owned();

    assert_eq!(folder(RUNNER), folder(SDK));
    assert!(SDK_TEXT.contains("sdk = _Sdk()"));
}
