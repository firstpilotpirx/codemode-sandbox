//! Probe 6, second half: `kill -9` of the host program.
//!
//! The host program is this program again, as the hidden command `hold`: it
//! starts one VM, names it on its output and waits to be killed.

use std::io::{BufRead, BufReader};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use std::{env, fs, thread};

use anyhow::{Context, Result, ensure};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};

use crate::home::Home;
use crate::probe6::{PROBE, saved_vms};
use crate::report::Report;
use crate::vm::{self, HostSocket, VmSpec, Way};
use crate::{hello, process, program};

/// A VM still there after this long outlives its host program.
const LIMIT: Duration = Duration::from_secs(60);
const TICK: Duration = Duration::from_millis(20);
/// The runtime gets this long to delete the saved state of an ended VM.
const STATE_LIMIT: Duration = Duration::from_secs(10);
const LONG_LIFE: u64 = 600;
const SHORT_LIFE: u64 = 15;
/// When a VM with that lifetime may end, in seconds; the Mac may be busy.
const LIFETIME_RANGE: std::ops::RangeInclusive<f64> = 14.0..=25.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Kind {
    LibraryAttached,
    LibraryDetached,
    ProgramAttached,
    /// `msb run` of `cat`, on a pipe the host program holds.
    ProgramPiped,
    ProgramDetached,
}

impl Kind {
    const fn of(way: Way) -> &'static [Self] {
        match way {
            Way::Library => &[Self::LibraryAttached, Self::LibraryDetached],
            Way::Program => &[
                Self::ProgramAttached,
                Self::ProgramPiped,
                Self::ProgramDetached,
            ],
        }
    }

    const fn way(self) -> Way {
        match self {
            Self::LibraryAttached | Self::LibraryDetached => Way::Library,
            Self::ProgramAttached | Self::ProgramPiped | Self::ProgramDetached => Way::Program,
        }
    }

    const fn name(self) -> &'static str {
        match self {
            Self::LibraryAttached | Self::ProgramAttached => "attached VM",
            Self::LibraryDetached | Self::ProgramDetached => "detached VM",
            Self::ProgramPiped => "attached VM whose command reads our pipe",
        }
    }
}

/// What `hold` prints once its VM runs.
#[derive(Deserialize, Serialize)]
struct Held {
    name: String,
    vm: u32,
    socket: PathBuf,
}

/// The hidden command `hold`: start a VM and wait for the end.
pub fn hold(kind: Kind, lifetime: u64) -> Result<()> {
    let socket = HostSocket::bind()?;
    let mut spec = VmSpec::product(kind.way(), socket.path());
    spec.detached = matches!(kind, Kind::LibraryDetached | Kind::ProgramDetached);
    spec.ends_with_stdin = kind == Kind::ProgramPiped;
    spec.max_duration = Duration::from_secs(lifetime);
    let vm = vm::open(kind.way(), &Home::main()?)?.start(&spec)?;
    let output = hello::say(&*vm)?;
    ensure!(hello::is_hello(&output), "{}", hello::show(&output));
    let held = Held {
        vm: vm.pid()?.context("no process holds the VM")?,
        name: spec.name,
        socket: socket.path().to_owned(),
    };
    println!("{}", serde_json::to_string(&held)?);
    loop {
        thread::sleep(LIMIT);
    }
}

pub fn run(report: &mut Report, way: Way, home: &Home) -> Result<()> {
    for &kind in Kind::of(way) {
        let survived = kill_holder(report, kind, home)?;
        if survived {
            lifetime_ends_it(report, kind, home)?;
        }
    }
    if way == Way::Program {
        kill_msb_run(report, home)?;
    }
    Ok(())
}

/// Returns whether the VM outlived the host program.
fn kill_holder(report: &mut Report, kind: Kind, home: &Home) -> Result<bool> {
    let (mut holder, held, _) = start_holder(kind, LONG_LIFE)?;
    process::signal(holder.id(), libc::SIGKILL)?;
    holder.wait()?;
    let ended = wait_for_end(held.vm, LIMIT)?;
    let target = format!("kill -9 of the host program: {}", kind.name());
    let detail = match ended {
        Some(after) => format!("the VM ended after {:.2} s", after.as_secs_f64()),
        None => format!("the VM still runs after {} s", LIMIT.as_secs()),
    };
    report.check(PROBE, Some(kind.way()), &target, ended.is_some(), &detail);
    if ended.is_some() {
        saved_state(report, kind, home, &held.name, "then its saved state")?;
    }
    clean(home, &held)?;
    Ok(ended.is_none())
}

/// D8: a VM that outlives its host program still ends at its `max_duration`.
fn lifetime_ends_it(report: &mut Report, kind: Kind, home: &Home) -> Result<()> {
    let (mut holder, held, started) = start_holder(kind, SHORT_LIFE)?;
    process::signal(holder.id(), libc::SIGKILL)?;
    holder.wait()?;
    let ended = wait_for_end(held.vm, Duration::from_secs(SHORT_LIFE) + LIMIT)?;
    let seconds = started.elapsed().as_secs_f64();
    let target = format!(
        "a lifetime of {SHORT_LIFE} s ends the orphan: {}",
        kind.name()
    );
    let detail = match ended {
        Some(_) => format!("ended {seconds:.1} s after its program started"),
        None => format!("still runs {seconds:.1} s after its program started"),
    };
    let on_time = ended.is_some() && LIFETIME_RANGE.contains(&seconds);
    report.check(PROBE, Some(kind.way()), &target, on_time, &detail);
    if ended.is_some() {
        saved_state(report, kind, home, &held.name, "then its saved state")?;
    }
    clean(home, &held)
}

/// Not our program but `msb run` itself dies.
fn kill_msb_run(report: &mut Report, home: &Home) -> Result<()> {
    let kind = Kind::ProgramAttached;
    let (mut holder, held, _) = start_holder(kind, LONG_LIFE)?;
    let runner = process::find(&home.msb(), "run", &held.name)?.context("no `msb run`")?;
    process::signal(runner, libc::SIGKILL)?;
    let ended = wait_for_end(held.vm, LIMIT)?;
    let detail = ended.map_or_else(
        || format!("the VM still runs after {} s", LIMIT.as_secs()),
        |after| format!("the VM ended after {:.2} s", after.as_secs_f64()),
    );
    let target = "kill -9 of `msb run` itself: attached VM";
    report.check(PROBE, Some(kind.way()), target, ended.is_some(), &detail);
    process::signal(holder.id(), libc::SIGKILL)?;
    holder.wait()?;
    clean(home, &held)
}

fn start_holder(kind: Kind, lifetime: u64) -> Result<(Child, Held, Instant)> {
    let name = kind.to_possible_value().context("no name")?;
    let started = Instant::now();
    let mut holder = Command::new(env::current_exe()?)
        .args(["hold", name.get_name(), &lifetime.to_string()])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut line = String::new();
    let stdout = holder.stdout.take().context("no output")?;
    BufReader::new(stdout).read_line(&mut line)?;
    match serde_json::from_str(&line) {
        Ok(held) => Ok((holder, held, started)),
        Err(error) => {
            holder.kill()?;
            holder.wait()?;
            Err(error).with_context(|| format!("the host program said {line:?}"))
        }
    }
}

fn wait_for_end(pid: u32, limit: Duration) -> Result<Option<Duration>> {
    let started = Instant::now();
    while started.elapsed() < limit {
        if !process::is_alive(pid)? {
            return Ok(Some(started.elapsed()));
        }
        thread::sleep(TICK);
    }
    Ok(None)
}

fn saved_state(
    report: &mut Report,
    kind: Kind,
    home: &Home,
    name: &str,
    target: &str,
) -> Result<()> {
    let started = Instant::now();
    let folder = home.path().join("sandboxes").join(name);
    let (mut listed, mut kept) = (true, true);
    while (listed || kept) && started.elapsed() < STATE_LIMIT {
        listed = saved_vms(home)?.iter().any(|saved| saved == name);
        kept = folder.exists();
        thread::sleep(TICK);
    }
    let yes_no = |there: bool| if there { "still there" } else { "gone" };
    let detail = format!("folder {}, `msb ls` entry {}", yes_no(kept), yes_no(listed));
    report.number(
        PROBE,
        Some(kind.way()),
        &format!("{target}: {}", kind.name()),
        &detail,
    );
    Ok(())
}

/// Remove whatever the killed program left.
fn clean(home: &Home, held: &Held) -> Result<()> {
    if saved_vms(home)?.contains(&held.name) {
        process::run_ok(program::msb(home).args(["rm", "--force", "--quiet", &held.name]))?;
    }
    if let Some(runner) = process::find(&home.msb(), "run", &held.name)? {
        process::signal(runner, libc::SIGKILL)?;
    }
    if let Some(vm) = process::vm_pid(&home.msb(), &held.name)? {
        process::signal(vm, libc::SIGKILL)?;
    }
    if held.socket.exists() {
        fs::remove_file(&held.socket)?;
    }
    Ok(())
}
