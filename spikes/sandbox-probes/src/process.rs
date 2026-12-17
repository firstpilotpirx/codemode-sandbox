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
    find(msb, "machine", name)
}

/// The process `<msb> <subcommand> … --name <name> …`.
pub fn find(msb: &Path, subcommand: &str, name: &str) -> Result<Option<u32>> {
    let start = format!("{subcommand} ");
    let named = format!(" --name {name} ");
    let found = all_of(msb)?.into_iter().find(|(_, arguments)| {
        arguments.starts_with(&start) && format!("{arguments} ").contains(&named)
    });
    Ok(found.map(|(pid, _)| pid))
}

/// Every process of one `msb` file, found by its full path: PID and arguments.
pub fn all_of(msb: &Path) -> Result<Vec<(u32, String)>> {
    let listing = run_ok(Command::new("/bin/ps").args(["-axww", "-o", "pid=,command="]))?;
    let start = format!("{} ", msb.display());
    let mut found = Vec::new();
    for line in listing.stdout.lines() {
        let Some((pid, command)) = line.trim_start().split_once(' ') else {
            continue;
        };
        if let Some(arguments) = command.trim_start().strip_prefix(&start) {
            found.push((pid.parse()?, arguments.to_owned()));
        }
    }
    Ok(found)
}

pub fn signal(pid: u32, signal: libc::c_int) -> Result<()> {
    // SAFETY: `kill` only takes numbers; every caller passes a PID it found by
    // the probes' own path or started itself.
    let code = unsafe { libc::kill(pid.try_into()?, signal) };
    if code != 0 {
        return Err(std::io::Error::last_os_error()).context("send a signal");
    }
    Ok(())
}

/// Memory of a process in MiB: resident, and the footprint macOS charges it.
pub fn memory_mib(pid: u32) -> Result<(f64, f64)> {
    const MIB: f64 = 1024.0 * 1024.0;
    let mut usage = std::mem::MaybeUninit::<libc::rusage_info_v4>::zeroed();
    // SAFETY: the buffer is as large as RUSAGE_INFO_V4 asks, and any bit
    // pattern, zeroes included, is a valid `rusage_info_v4`.
    let (code, usage) = unsafe {
        let code = libc::proc_pid_rusage(
            pid.try_into()?,
            libc::RUSAGE_INFO_V4,
            usage.as_mut_ptr().cast(),
        );
        (code, usage.assume_init())
    };
    if code != 0 {
        return Err(std::io::Error::last_os_error()).context("read the memory of a process");
    }
    Ok((
        usage.ri_resident_size as f64 / MIB,
        usage.ri_phys_footprint as f64 / MIB,
    ))
}
