//! One script inside its VM.

use ::microsandbox::sandbox::ExecOptionsBuilder;
use ::microsandbox::{ExecEvent, ExecHandle, Sandbox};

use crate::adapters::secondary::sandbox::microsandbox::vm_recipe::{RUNNER, WORK_FOLDER};
use crate::core::application::port_errors::SandboxError;
use crate::core::application::script_value_object::ScriptValueObject;
use crate::core::domain::error_tail_value_object::ErrorTailValueObject;
use crate::core::domain::printed_output_value_object::PrintedOutputValueObject;
use crate::core::domain::script_result_value_object::{ScriptEndingEnum, ScriptResultValueObject};

const PYTHON: &str = "python";

/// What a script wrote so far.
pub(crate) struct ScriptRun<'a> {
    script: &'a ScriptValueObject,
    printed: PrintedOutputValueObject,
    error_tail: ErrorTailValueObject,
}

impl<'a> ScriptRun<'a> {
    pub(crate) fn new(script: &'a ScriptValueObject) -> Self {
        Self {
            script,
            printed: PrintedOutputValueObject::new(script.result_bytes),
            error_tail: ErrorTailValueObject::default(),
        }
    }

    /// Runs the script to its end, its time limit or the loss of the VM.
    pub(crate) async fn run(
        mut self,
        vm: &Sandbox,
    ) -> Result<ScriptResultValueObject, SandboxError> {
        let limit = self.script.time_limit;
        let ending = tokio::time::timeout(limit, self.start_and_follow(vm))
            .await
            .unwrap_or(Ok(ScriptEndingEnum::TimeLimitReached { limit }))?;
        Ok(ScriptResultValueObject {
            ending,
            printed: self.printed,
            error_tail: self.error_tail,
        })
    }

    async fn start_and_follow(&mut self, vm: &Sandbox) -> Result<ScriptEndingEnum, SandboxError> {
        let code = self.script.code.clone();
        let running = vm
            .exec_stream_with(PYTHON, |options| with_code(options, code))
            .await?;
        self.follow(running).await
    }

    /// The events stop without an end when the VM is gone.
    async fn follow(&mut self, mut running: ExecHandle) -> Result<ScriptEndingEnum, SandboxError> {
        while let Some(event) = running.recv().await {
            self.keep(&event);
            if let Some(ending) = ending_of(&event) {
                return ending;
            }
        }
        Ok(ScriptEndingEnum::SandboxLost)
    }

    fn keep(&mut self, event: &ExecEvent) {
        if let ExecEvent::Stdout(bytes) = event {
            self.printed.push(bytes);
        }
        if let ExecEvent::Stderr(bytes) = event {
            self.error_tail.push(bytes);
        }
    }
}

fn with_code(options: ExecOptionsBuilder, code: String) -> ExecOptionsBuilder {
    options
        .arg(RUNNER)
        .env("HOME", WORK_FOLDER)
        .stdin_bytes(code)
}

fn ending_of(event: &ExecEvent) -> Option<Result<ScriptEndingEnum, SandboxError>> {
    if let ExecEvent::Failed(failure) = event {
        return Some(Err(SandboxError::Unusable(format!(
            "Python did not start: {failure:?}"
        ))));
    }
    if let ExecEvent::Exited { code } = event {
        return Some(Ok(ScriptEndingEnum::Ended { exit_code: *code }));
    }
    None
}

#[cfg(test)]
#[path = "script_run_test.rs"]
mod script_run_test;
