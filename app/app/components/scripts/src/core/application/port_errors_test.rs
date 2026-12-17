use super::{RuntimeFilesError, SandboxError, SettingsError};

#[test]
fn a_settings_error_is_its_own_text() {
    let text = "settings.toml, line 2: unknown entry `timeout_secs`";
    assert_eq!(SettingsError(text.to_owned()).to_string(), text);
}

#[test]
fn an_unknown_file_is_named_with_both_hashes() {
    let error = RuntimeFilesError::UnknownFile {
        file: "runtime.tar.gz".to_owned(),
        expected: "5dc0".to_owned(),
        got: "91be".to_owned(),
    };
    assert_eq!(
        error.to_string(),
        "runtime.tar.gz is not the known file: expected SHA-256 5dc0, got 91be"
    );
}

#[test]
fn a_closed_program_says_that_it_ends() {
    assert!(SandboxError::Closed.to_string().contains("ending"));
}
