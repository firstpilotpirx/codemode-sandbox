//! Runs `setup` of the built program where it must fail before it downloads anything.

use std::process::Command;

const LONGER_THAN_A_SOCKET_PATH: usize = 120;

#[test]
fn a_folder_with_a_too_long_path_is_refused() {
    let parent = tempfile::tempdir_in("/tmp").unwrap();
    let folder = parent.path().join("x".repeat(LONGER_THAN_A_SOCKET_PATH));

    let output = Command::new(env!("CARGO_BIN_EXE_codemode-sandbox"))
        .arg("setup")
        .env("CODEMODE_SANDBOX_HOME", &folder)
        .env_remove("FORCE_COLOR")
        .output()
        .unwrap();

    let complained = String::from_utf8_lossy(&output.stderr);
    let start = format!(
        "error: the folder {} has a path too long for the sockets in it",
        folder.display()
    );
    assert!(complained.starts_with(&start), "{complained}");
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stdout, b"");
    assert!(!folder.exists());
}
