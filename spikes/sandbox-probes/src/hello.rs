//! `hello`: the VM of D2 runs Python, each way.

use anyhow::{Context, Result, ensure};

use crate::home::Home;
use crate::process::{self, Output};
use crate::report::Report;
use crate::vm::{self, HostSocket, USER, Vm, VmSpec, Way};

const PROBE: &str = "hello";
const SCRIPT: &str = "import os, sys; print('hello', sys.version.split()[0], os.getuid())";
const EXPECTED: &str = "hello 3.14.11 1000";

pub fn run(report: &mut Report, ways: &[Way]) -> Result<()> {
    let home = Home::main()?;
    for &way in ways {
        for detached in [false, true] {
            let target = if detached { "detached" } else { "attached" };
            match start_and_say(way, &home, Some(detached)) {
                Ok(output) => {
                    report.check(PROBE, Some(way), target, is_hello(&output), &show(&output));
                }
                Err(error) => report.fail(PROBE, Some(way), target, &format!("{error:#}")),
            }
        }
    }
    Ok(())
}

/// Start the VM of D2 in `home`, say hello from Python and destroy the VM.
pub fn once(way: Way, home: &Home) -> Result<Output> {
    start_and_say(way, home, None)
}

fn start_and_say(way: Way, home: &Home, detached: Option<bool>) -> Result<Output> {
    let socket = HostSocket::bind()?;
    let mut spec = VmSpec::product(way, socket.path());
    spec.detached = detached.unwrap_or(spec.detached);
    let vm = vm::open(way, home)?.start(&spec)?;
    let pid = vm.pid()?.context("no process holds the VM")?;
    let output = say(&*vm)?;
    vm.destroy()?;
    ensure!(
        !process::is_alive(pid)?,
        "the VM process outlived its destruction"
    );
    Ok(output)
}

pub fn say(vm: &dyn Vm) -> Result<Output> {
    vm.exec(USER, &["python", "-c", SCRIPT])
}

pub fn is_hello(output: &Output) -> bool {
    output.code == 0 && output.stdout.trim() == EXPECTED
}

pub fn show(output: &Output) -> String {
    format!(
        "exit {}: {} {}",
        output.code,
        output.stdout.trim(),
        output.stderr.trim()
    )
}
