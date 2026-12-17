//! Probe 7: the runtime from a plain download, in new empty folders.

use std::path::Path;
use std::process::Command;
use std::time::{Instant, SystemTime};
use std::{fs, io};

use anyhow::{Context, Result, ensure};

use crate::home::{self, Home};
use crate::report::Report;
use crate::runtime::{self, CURRENT, PREVIOUS};
use crate::vm::{self, HostSocket, VmSpec, Way};
use crate::{hello, process};

const PROBE: &str = "probe7";
const QUARANTINE: &str = "com.apple.quarantine";

pub fn run(report: &mut Report, ways: &[Way], control: bool) -> Result<()> {
    let default_home = home::default_msb_home()?;
    let before = state(&default_home)?;
    for &way in ways {
        if control {
            without_msb(report, way)?;
        } else {
            from_empty_folder(report, way)?;
            beside_previous(report, way)?;
        }
    }
    let after = state(&default_home)?;
    let detail = match &after {
        None => "does not exist",
        Some(_) if before == after => "exists and is unchanged",
        Some(_) => "created or changed",
    };
    report.check(
        PROBE,
        None,
        "~/.microsandbox untouched",
        before == after,
        detail,
    );
    Ok(())
}

/// Control: no `msb` in the folder, so the VM must not start.
fn without_msb(report: &mut Report, way: Way) -> Result<()> {
    let home = fresh("e")?;
    let target = "control: no msb in the folder";
    match hello::once(way, &home) {
        Ok(output) => report.pass(PROBE, Some(way), target, &hello::show(&output)),
        Err(error) => report.fail(PROBE, Some(way), target, &format!("{error:#}")),
    }
    home.remove()
}

fn from_empty_folder(report: &mut Report, way: Way) -> Result<()> {
    let home = fresh("f")?;
    let started = Instant::now();
    let result = runtime::install(CURRENT, &home)
        .and_then(|()| no_quarantine(&home))
        .and_then(|()| hello::once(way, &home));
    let target = "empty folder, no dialog waited for";
    match result {
        Ok(output) => {
            let detail = format!(
                "{}; download, image pull and run took {:.1} s",
                hello::show(&output),
                started.elapsed().as_secs_f64()
            );
            report.check(PROBE, Some(way), target, hello::is_hello(&output), &detail);
        }
        Err(error) => report.fail(PROBE, Some(way), target, &format!("{error:#}")),
    }
    home.remove()
}

/// A VM of v0.8.4 and one of v0.8.5 run at the same time, each from its folder.
fn beside_previous(report: &mut Report, way: Way) -> Result<()> {
    let previous = fresh("o")?;
    let current = fresh("n")?;
    let target = "beside a v0.8.4 runtime";
    match both_versions(way, &previous, &current) {
        Ok((ok, detail)) => report.check(PROBE, Some(way), target, ok, &detail),
        Err(error) => report.fail(PROBE, Some(way), target, &format!("{error:#}")),
    }
    previous.remove()?;
    current.remove()
}

fn both_versions(way: Way, previous: &Home, current: &Home) -> Result<(bool, String)> {
    runtime::install(PREVIOUS, previous)?;
    runtime::install(CURRENT, current)?;
    let versions = [
        runtime::installed_version(previous)?,
        runtime::installed_version(current)?,
    ];
    ensure!(versions[0].ends_with(PREVIOUS.version), "{}", versions[0]);
    ensure!(versions[1].ends_with(CURRENT.version), "{}", versions[1]);

    // The old runtime belongs to some other program, so `msb` itself starts it.
    let old_socket = HostSocket::bind()?;
    let old_vm = vm::open(Way::Program, previous)?
        .start(&VmSpec::product(Way::Program, old_socket.path()))
        .context("start the v0.8.4 VM")?;
    let new_socket = HostSocket::bind()?;
    let new_vm = vm::open(way, current)?
        .start(&VmSpec::product(way, new_socket.path()))
        .context("start the v0.8.5 VM")?;
    let old_pid = old_vm.pid()?.context("no process of the v0.8.4 VM")?;
    let new_pid = new_vm.pid()?.context("no process of the v0.8.5 VM")?;
    let old_hello = hello::say(&*old_vm)?;
    let new_hello = hello::say(&*new_vm)?;
    new_vm.destroy()?;
    old_vm.destroy()?;

    let ok = old_pid != new_pid && hello::is_hello(&old_hello) && hello::is_hello(&new_hello);
    let detail = format!(
        "{}: {}; {}: {}",
        versions[0],
        hello::show(&old_hello),
        versions[1],
        hello::show(&new_hello)
    );
    Ok((ok, detail))
}

fn fresh(name: &str) -> Result<Home> {
    let home = Home::named(name)?;
    home.remove()?;
    fs::create_dir_all(home.path())?;
    Ok(home)
}

/// macOS asks the user about a program only when this mark is on the file.
fn no_quarantine(home: &Home) -> Result<()> {
    for file in [home.msb(), home.libkrunfw()] {
        let listing = process::run_ok(Command::new("/usr/bin/xattr").arg(&file))?;
        ensure!(
            !listing.stdout.contains(QUARANTINE),
            "{} is quarantined",
            file.display()
        );
    }
    Ok(())
}

/// Every path under `folder` with its size and time; `None` when it is absent.
fn state(folder: &Path) -> Result<Option<Vec<(String, u64, SystemTime)>>> {
    match fs::symlink_metadata(folder) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
        other => other?,
    };
    let mut found = Vec::new();
    let mut open = vec![folder.to_owned()];
    while let Some(path) = open.pop() {
        let metadata = fs::symlink_metadata(&path)?;
        let entry = (
            path.display().to_string(),
            metadata.len(),
            metadata.modified()?,
        );
        found.push(entry);
        if metadata.is_dir() {
            for child in fs::read_dir(&path)? {
                open.push(child?.path());
            }
        }
    }
    found.sort();
    Ok(Some(found))
}
