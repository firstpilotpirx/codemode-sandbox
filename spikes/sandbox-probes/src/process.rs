//! Running commands and finding the probes' own processes.

use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::{Context, Result, bail};

/// What a command answered, on the Mac or in a VM.
#[derive(Clone, Debug)]
pub struct Output {
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

/// Run a command with no input and collect its output.
pub fn run(command: &mut Command) -> Result<Output> {
    let output = command
        .stdin(Stdio::null())
        .output()
        .with_context(|| format!("start {}", command.get_program().to_string_lossy()))?;
    Ok(Output {
        code: output.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
    })
}

/// Like [`run`], but a non-zero exit is an error.
pub fn run_ok(command: &mut Command) -> Result<Output> {
    let output = run(command)?;
    if output.code != 0 {
        bail!(
            "{} exited with {}: {}",
            command.get_program().to_string_lossy(),
            output.code,
            output.stderr.trim()
        );
    }
    Ok(output)
}

/// Whether the process exists; a finished one its parent has not collected yet
/// counts as gone.
pub fn is_alive(pid: u32) -> Result<bool> {
    let state = run(Command::new("/bin/ps").args(["-o", "state=", "-p", &pid.to_string()]))?;
    let state = state.stdout.trim();
    Ok(!state.is_empty() && !state.starts_with('Z'))
}

/// The VM process of one sandbox: `<msb> machine … --name <name> …`.
///
/// Matched by the full path of the probes' own `msb` and the VM's name, never
/// by the bare program name.
pub fn vm_pid(msb: &Path, name: &str) -> Result<Option<u32>> {
    let listing = run_ok(Command::new("/bin/ps").args(["-axww", "-o", "pid=,command="]))?;
    let start = format!("{} machine ", msb.display());
    let named = format!(" --name {name} ");
    for line in listing.stdout.lines() {
        let Some((pid, command)) = line.trim_start().split_once(' ') else {
            continue;
        };
        if command.trim_start().starts_with(&start) && command.contains(&named) {
            return Ok(Some(pid.parse()?));
        }
    }
    Ok(None)
}
