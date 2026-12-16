//! Probe 6, first half: 100 VMs leave nothing behind.

use std::collections::BTreeMap;
use std::os::unix::fs::MetadataExt;
use std::path::Path;
use std::{fs, io};

use anyhow::{Result, ensure};

use crate::home::Home;
use crate::report::Report;
use crate::vm::{self, HostSocket, Starter, VmSpec, Way};
use crate::{hello, killed, process, program};

pub const PROBE: &str = "probe6";
const WARM_UP: usize = 3;
const HALF: usize = 50;
const REUSED: usize = 20;
/// `stat` counts allocated space in blocks of this size.
const BLOCK: u64 = 512;

pub fn run(report: &mut Report, ways: &[Way], control: bool) -> Result<()> {
    let home = Home::main()?;
    for &way in ways {
        if control {
            one_left_running(report, way, &home)?;
        } else {
            hundred(report, way, &home)?;
            same_name(report, way, &home)?;
            killed::run(report, way, &home)?;
        }
    }
    Ok(())
}

/// Control: one VM is not destroyed, so the checks must find it.
fn one_left_running(report: &mut Report, way: Way, home: &Home) -> Result<()> {
    let socket = HostSocket::bind()?;
    let vm = vm::open(way, home)?.start(&VmSpec::product(way, socket.path()))?;
    nothing_left(report, way, home, "control: one VM left running")?;
    vm.destroy()
}

fn hundred(report: &mut Report, way: Way, home: &Home) -> Result<()> {
    let starter = vm::open(way, home)?;
    one_after_another(&*starter, way, WARM_UP, None)?;
    let start = Size::of(home.path())?;
    one_after_another(&*starter, way, HALF, None)?;
    let middle = Size::of(home.path())?;
    one_after_another(&*starter, way, HALF, None)?;
    let end = Size::of(home.path())?;

    nothing_left(report, way, home, "after 100 VMs")?;
    report.check(
        PROBE,
        Some(way),
        "100 VMs: the second 50 add no file and no disk space",
        end.entries() <= middle.entries() && end.bytes() <= middle.bytes(),
        &format!(
            "first 50: {}; second 50: {}",
            middle.growth_from(&start),
            end.growth_from(&middle)
        ),
    );
    Ok(())
}

/// The same check when the product gives every VM the same name again.
fn same_name(report: &mut Report, way: Way, home: &Home) -> Result<()> {
    let starter = vm::open(way, home)?;
    one_after_another(&*starter, way, WARM_UP, Some("reused"))?;
    let before = Size::of(home.path())?;
    one_after_another(&*starter, way, REUSED, Some("reused"))?;
    let after = Size::of(home.path())?;
    report.number(
        PROBE,
        Some(way),
        &format!("{REUSED} more VMs that reuse one name"),
        &after.growth_from(&before),
    );
    Ok(())
}

fn one_after_another(
    starter: &dyn Starter,
    way: Way,
    count: usize,
    name: Option<&str>,
) -> Result<()> {
    for _ in 0..count {
        let socket = HostSocket::bind()?;
        let mut spec = VmSpec::product(way, socket.path());
        if let Some(name) = name {
            name.clone_into(&mut spec.name);
        }
        let vm = starter.start(&spec)?;
        let output = hello::say(&*vm)?;
        ensure!(hello::is_hello(&output), "{}", hello::show(&output));
        vm.destroy()?;
    }
    Ok(())
}

/// No process of this home, no saved VM, no socket.
fn nothing_left(report: &mut Report, way: Way, home: &Home, when: &str) -> Result<()> {
    let processes = process::all_of(&home.msb())?.len();
    let saved = saved_vms(home)?;
    let folders = fs::read_dir(home.path().join("sandboxes"))?.count();
    let mut check = |what: &str, count: usize| {
        let target = format!("{when}: {what}");
        report.check(PROBE, Some(way), &target, count == 0, &count.to_string());
    };
    check("msb processes", processes);
    check("VMs in `msb ls`", saved.len());
    check("folders of saved VMs", folders);
    if !when.starts_with("control") {
        check("sockets", fs::read_dir(HostSocket::folder()?)?.count());
    }
    Ok(())
}

pub fn saved_vms(home: &Home) -> Result<Vec<String>> {
    let listing = process::run_ok(program::msb(home).args(["ls", "--quiet"]))?;
    let names = listing.stdout.lines().map(str::trim);
    Ok(names
        .filter(|name| !name.is_empty())
        .map(str::to_owned)
        .collect())
}

/// Entries and allocated bytes of each folder directly under a home.
struct Size(BTreeMap<String, (u64, u64)>);

impl Size {
    fn of(home: &Path) -> Result<Self> {
        let mut folders = BTreeMap::new();
        for entry in fs::read_dir(home)? {
            let entry = entry?;
            let mut total = (0, 0);
            add(&entry.path(), &mut total)?;
            let name = entry.file_name().to_string_lossy().into_owned();
            folders.insert(name, total);
        }
        Ok(Self(folders))
    }

    fn entries(&self) -> u64 {
        self.0.values().map(|(entries, _)| entries).sum()
    }

    fn bytes(&self) -> u64 {
        self.0.values().map(|(_, bytes)| bytes).sum()
    }

    fn growth_from(&self, earlier: &Self) -> String {
        let mut changes = Vec::new();
        for (name, &(entries, bytes)) in &self.0 {
            let (old_entries, old_bytes) = earlier.0.get(name).copied().unwrap_or((0, 0));
            if (entries, bytes) != (old_entries, old_bytes) {
                let files = entries.cast_signed() - old_entries.cast_signed();
                let kib = (bytes.cast_signed() - old_bytes.cast_signed()) / 1024;
                changes.push(format!("{name}/ {files:+} files, {kib:+} KiB"));
            }
        }
        if changes.is_empty() {
            return "no change".to_owned();
        }
        changes.join(", ")
    }
}

fn add(path: &Path, total: &mut (u64, u64)) -> Result<()> {
    let metadata = match fs::symlink_metadata(path) {
        // SQLite removes its side files when the last reader closes.
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        other => other?,
    };
    total.0 += 1;
    total.1 += metadata.blocks() * BLOCK;
    if metadata.is_dir() {
        for child in fs::read_dir(path)? {
            add(&child?.path(), total)?;
        }
    }
    Ok(())
}
