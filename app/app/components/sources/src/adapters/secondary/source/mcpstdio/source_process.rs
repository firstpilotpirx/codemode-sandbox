use std::{collections::BTreeMap, io, process::Stdio, time::Duration};

use nix::{
    sys::signal::{Signal, killpg},
    unistd::Pid,
};
use tokio::{
    process::{Child, ChildStdin, ChildStdout, Command},
    time::timeout,
};

use crate::core::domain::{
    source_settings_value_object::SourceSettingsValueObject,
    source_unavailable_error::SourceUnavailableError,
};

const GIVEN_TO_EVERY_SOURCE: [&str; 3] = ["PATH", "HOME", "LANG"];
const TIME_TO_END: Duration = Duration::from_secs(2);
const TIME_TO_NOTICE_THE_END: Duration = Duration::from_millis(500);

/// The process of a source, in a process group of its own. Dropping it ends the whole group.
pub(super) struct SourceProcess {
    child: Child,
    group: Option<Pid>,
}

/// What the program reads from a source and writes to it.
pub(super) struct SourcePipes {
    pub(super) output: ChildStdout,
    pub(super) input: ChildStdin,
}

impl SourceProcess {
    /// Starts the command of the settings with the variables meant for it, taken from `host`.
    pub(super) fn start(
        settings: &SourceSettingsValueObject,
        host: &BTreeMap<String, String>,
    ) -> Result<(Self, SourcePipes), SourceUnavailableError> {
        let mut child = Command::new(&settings.program)
            .args(&settings.arguments)
            .env_clear()
            .envs(variables_for(settings, host)?)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .process_group(0)
            .kill_on_drop(true)
            .spawn()
            .map_err(|error| start_failure(&settings.program, &error))?;
        let pipes = child.stdout.take().zip(child.stdin.take());
        let group = child.id().and_then(|id| i32::try_from(id).ok());
        let process = Self {
            child,
            group: group.map(Pid::from_raw),
        };
        let (output, input) =
            pipes.ok_or_else(|| SourceUnavailableError("it has no input or output".to_owned()))?;
        Ok((process, SourcePipes { output, input }))
    }

    pub(super) fn has_ended(&mut self) -> bool {
        !matches!(self.child.try_wait(), Ok(None))
    }

    /// How the process ended, when it did or does within a moment.
    pub(super) async fn end_status(&mut self) -> Option<String> {
        let status = timeout(TIME_TO_NOTICE_THE_END, self.child.wait()).await;
        status.ok()?.ok().map(|status| status.to_string())
    }

    /// Asks the process and its children to end, and ends those that stay.
    pub(super) async fn end(mut self) {
        self.signal(Signal::SIGTERM);
        let ended = timeout(TIME_TO_END, self.child.wait()).await.is_ok();
        self.signal(Signal::SIGKILL);
        self.group = None;
        if !ended {
            self.child.wait().await.ok();
        }
    }

    fn signal(&self, signal: Signal) {
        if let Some(group) = self.group {
            // WHY: a group that has already ended gets no signal, and that is no failure.
            killpg(group, signal).ok();
        }
    }
}

impl Drop for SourceProcess {
    fn drop(&mut self) {
        self.signal(Signal::SIGKILL);
    }
}

fn start_failure(program: &str, error: &io::Error) -> SourceUnavailableError {
    let reason = if error.kind() == io::ErrorKind::NotFound {
        format!("command not found: {program}")
    } else {
        format!("{}: {program}", error.kind())
    };
    SourceUnavailableError(reason)
}

/// A missing variable is named by the entry it is for: the other side of `env_from` may hold a key
/// that a user put there by mistake.
fn variables_for(
    settings: &SourceSettingsValueObject,
    host: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, String>, SourceUnavailableError> {
    let mut variables: BTreeMap<String, String> = GIVEN_TO_EVERY_SOURCE
        .iter()
        .filter_map(|name| host.get_key_value(*name))
        .map(|(name, value)| (name.clone(), value.clone()))
        .collect();
    variables.extend(settings.environment.clone());
    for (name, host_name) in &settings.environment_from {
        let value = host.get(host_name).ok_or_else(|| {
            let reason = format!("the variable that `env_from` names for `{name}` is not set");
            SourceUnavailableError(reason)
        })?;
        variables.insert(name.clone(), value.clone());
    }
    Ok(variables)
}

#[cfg(test)]
#[path = "source_process_test.rs"]
mod source_process_test;
