//! The words of `setup`.

use crate::core::application::port_errors::RuntimeFilesError;
use crate::core::application::prepare_runtime_use_case::PrepareRuntimeError;
use crate::core::domain::preparation_step_enum::PreparationStepEnum;

const READY: &str = include_str!("setup_ready.txt");
const MIB: u64 = 1024 * 1024;
const SHOWN_HASH: usize = 12;

const VM_RUNTIME: StepText = StepText {
    step: PreparationStepEnum::VmRuntime,
    label: "VM runtime     ",
    note: ", hash checked",
};
const PYTHON_IMAGE: StepText = StepText {
    step: PreparationStepEnum::PythonImage,
    label: "Python image   ",
    note: "",
};
const TEST_SCRIPT: StepText = StepText {
    step: PreparationStepEnum::TestScript,
    label: "Test script    ",
    note: "ran in a sandbox",
};

struct StepText {
    step: PreparationStepEnum,
    /// As wide as the widest label and the gap behind it.
    label: &'static str,
    /// Stands behind the version.
    note: &'static str,
}

/// What `setup` says about a failure: beside the step's name, under it and at the end.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct FailureText {
    pub(super) reason: String,
    pub(super) details: Vec<String>,
    pub(super) advice: &'static str,
}

pub(super) fn label(step: PreparationStepEnum) -> &'static str {
    text_of(step).label
}

/// What a finished step brought.
pub(super) fn success(step: PreparationStepEnum, version: Option<&str>) -> String {
    format!("{}{}", version.unwrap_or_default(), text_of(step).note)
}

fn text_of(step: PreparationStepEnum) -> StepText {
    [VM_RUNTIME, PYTHON_IMAGE]
        .into_iter()
        .find(|text| text.step == step)
        .unwrap_or(TEST_SCRIPT)
}

/// How much is fetched so far, in whole MiB.
pub(super) fn fetched(bytes: u64, total: Option<u64>) -> String {
    let bytes = bytes / MIB;
    total.map_or_else(
        || format!("{bytes} MiB"),
        |total| format!("{bytes} of {} MiB", total / MIB),
    )
}

pub(super) fn failure(error: &PrepareRuntimeError) -> FailureText {
    if let PrepareRuntimeError::RuntimeFiles(RuntimeFilesError::UnknownFile {
        file,
        expected,
        got,
    }) = error
    {
        return unknown_file(file, expected, got);
    }
    FailureText {
        reason: error.to_string(),
        details: Vec::new(),
        advice: "Scripts cannot run yet. Try again.",
    }
}

fn unknown_file(file: &str, expected: &str, got: &str) -> FailureText {
    FailureText {
        reason: format!("{file} is not the known file"),
        details: vec![
            format!("expected SHA-256 {}", short(expected)),
            format!("got              {}", short(got)),
        ],
        advice: "Nothing was installed. Try again; if it repeats, do not use this network.",
    }
}

fn short(hash: &str) -> String {
    hash.chars().take(SHOWN_HASH).chain(['…']).collect()
}

/// What to do next. `settings_path` is already painted.
pub(super) fn ready(settings_path: &str) -> String {
    READY.replace("{settings}", settings_path)
}

#[cfg(test)]
#[path = "setup_text_test.rs"]
mod setup_text_test;
