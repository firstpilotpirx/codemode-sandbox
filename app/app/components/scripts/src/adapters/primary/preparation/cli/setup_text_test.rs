use super::{failure, fetched, label, ready, success};
use crate::core::application::port_errors::{RuntimeFilesError, SandboxError};
use crate::core::application::prepare_runtime_use_case::PrepareRuntimeError;
use crate::core::domain::preparation_step_enum::PreparationStepEnum;

const MIB: u64 = 1024 * 1024;

#[test]
fn names_each_step_in_one_column() {
    assert_eq!(label(PreparationStepEnum::VmRuntime), "VM runtime     ");
    assert_eq!(label(PreparationStepEnum::PythonImage), "Python image   ");
    assert_eq!(label(PreparationStepEnum::TestScript), "Test script    ");
}

#[test]
fn says_what_a_step_brought() {
    assert_eq!(
        success(PreparationStepEnum::VmRuntime, Some("microsandbox 0.8.5")),
        "microsandbox 0.8.5, hash checked"
    );
    assert_eq!(
        success(PreparationStepEnum::PythonImage, Some("Python 3.14.11")),
        "Python 3.14.11"
    );
    assert_eq!(
        success(PreparationStepEnum::TestScript, None),
        "ran in a sandbox"
    );
}

#[test]
fn tells_the_fetched_amount_with_and_without_a_total() {
    assert_eq!(fetched(12 * MIB, Some(60 * MIB)), "12 of 60 MiB");
    assert_eq!(fetched(12 * MIB + 1, None), "12 MiB");
}

#[test]
fn an_unknown_file_is_named_with_both_hashes() {
    let error = PrepareRuntimeError::RuntimeFiles(RuntimeFilesError::UnknownFile {
        file: "runtime.tar.gz".to_owned(),
        expected: "5dc0644162ea8793".to_owned(),
        got: "91be0c77d2f30000".to_owned(),
    });

    let text = failure(&error);

    assert_eq!(text.reason, "runtime.tar.gz is not the known file");
    assert_eq!(
        text.details,
        [
            "expected SHA-256 5dc0644162ea…",
            "got              91be0c77d2f3…"
        ]
    );
    assert_eq!(
        text.advice,
        "Nothing was installed. Try again; if it repeats, do not use this network."
    );
}

#[test]
fn other_troubles_are_told_in_their_own_words() {
    let download = PrepareRuntimeError::RuntimeFiles(RuntimeFilesError::Download {
        file: "runtime.tar.gz".to_owned(),
        reason: "no network".to_owned(),
    });
    let sandbox = PrepareRuntimeError::Sandbox(SandboxError::Unusable("no image".to_owned()));

    let (download, sandbox) = (failure(&download), failure(&sandbox));

    assert_eq!(
        download.reason,
        "runtime.tar.gz could not be downloaded: no network"
    );
    assert_eq!(sandbox.reason, "the sandbox could not be used: no image");
    for text in [download, sandbox] {
        assert_eq!(text.details, Vec::<String>::new());
        assert_eq!(text.advice, "Scripts cannot run yet. Try again.");
    }
}

#[test]
fn the_end_names_the_settings_the_agent_and_the_licenses() {
    let text = ready("~/settings.toml");

    assert!(
        text.starts_with("\nReady. Next:\n  1. Name your sources in ~/settings.toml\n"),
        "{text}"
    );
    assert!(text.contains("claude mcp add codemode-sandbox"), "{text}");
    assert!(text.contains("(GPL-2.0)"), "{text}");
    assert!(text.ends_with("microsandbox.\n"), "{text}");
}
