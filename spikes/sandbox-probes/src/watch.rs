//! `sleep-watch`: one VM per way waits in the background for the Mac to sleep.
//! It never puts the Mac to sleep and never keeps it awake.

use std::fs::{self, File};
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{self as std_process, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};
use std::{env, io, thread};

use anyhow::{Context, Result, ensure};

use crate::awake::{Finding, Watched};
use crate::clock::Reading;
use crate::home::{self, Home};
use crate::report::Report;
use crate::runtime::{self, CURRENT};
use crate::vm::{self, HostSocket, VmSpec, Way};
use crate::{hello, process};

const PROBE: &str = "sleep-watch";
/// Its own `MSB_HOME`, so the other probes never count its VMs.
const HOME: &str = "sw";
const TICK: Duration = Duration::from_secs(2);
const HEARTBEAT: Duration = Duration::from_secs(60);
/// The runtime sets the VM's clock about once a minute.
const SETTLE: Duration = Duration::from_secs(90);
const DAY: Duration = Duration::from_secs(24 * 60 * 60);
const WATCH_LIFE: Duration = Duration::from_secs(7 * 24 * 60 * 60);
const MOST_SLEEPS: usize = 5;
const STOP_LIMIT: Duration = Duration::from_secs(60);
const CONTROL_JUMP: Duration = Duration::from_secs(3600);

/// The watcher's files, beside its home.
struct Files {
    result: PathBuf,
    pid: PathBuf,
    stop: PathBuf,
    binary: PathBuf,
    log: PathBuf,
    sockets: PathBuf,
}

impl Files {
    fn new() -> Result<Self> {
        let root = home::root()?;
        Ok(Self {
            result: root.join("sleep-watch.txt"),
            pid: root.join("sleep-watch.pid"),
            stop: root.join("sleep-watch.stop"),
            binary: root.join("sleep-watch"),
            log: root.join("sleep-watch.log"),
            sockets: root.join("ss"),
        })
    }

    /// The PID of the watcher, when it runs.
    fn running(&self) -> Result<Option<u32>> {
        let pid: u32 = match fs::read_to_string(&self.pid) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            other => other?.trim().parse()?,
        };
        let command =
            process::run(Command::new("/bin/ps").args(["-o", "command=", "-p", &pid.to_string()]))?;
        let ours = command.stdout.starts_with(&*self.binary.to_string_lossy());
        Ok(ours.then_some(pid))
    }
}

/// Start the watcher, or show what a running one has seen.
pub fn start(report: &mut Report, ways: &[Way]) -> Result<()> {
    let files = Files::new()?;
    if files.running()?.is_none() {
        launch(&files, ways)?;
    }
    let pid = files.running()?.context("the watcher did not stay")?;
    report.number(PROBE, None, "runs in the background", &format!("PID {pid}"));
    show(report, &files)
}

fn show(report: &mut Report, files: &Files) -> Result<()> {
    journal(report, &fs::read_to_string(&files.result)?);
    Ok(())
}

/// Every line of the result file; its FAIL lines count as FAIL here too.
fn journal(report: &mut Report, seen: &str) {
    for line in seen.lines() {
        let fields: Vec<&str> = line.split(" | ").collect();
        if let [way, target, "FAIL", detail] = fields[..] {
            report.fail(PROBE, None, target, &format!("{way}: {detail}"));
        } else {
            report.number(PROBE, None, "result file", line);
        }
    }
}

/// What the watcher has seen so far; starts nothing.
pub fn status(report: &mut Report) -> Result<()> {
    let files = Files::new()?;
    let seen = fs::read_to_string(&files.result).unwrap_or_default();
    if seen.contains("the Mac slept") {
        journal(report, &seen);
        return Ok(());
    }
    let watching = if files.running()?.is_some() {
        "the watcher runs and saw no sleep yet"
    } else {
        "the watcher does not run"
    };
    let why = format!("{watching}; start or show it: cargo run --release -- sleep-watch");
    report.not_checked(PROBE, "a VM after the Mac slept", &why);
    Ok(())
}

fn launch(files: &Files, ways: &[Way]) -> Result<()> {
    let home = Home::named(HOME)?;
    if !home.msb().exists() {
        runtime::install(CURRENT, &home)?;
    }
    for &way in ways {
        hello::once(way, &home)?;
    }
    for old in [&files.result, &files.stop, &files.binary] {
        if old.exists() {
            fs::remove_file(old)?;
        }
    }
    // A copy, so that a later build does not replace the running program.
    fs::copy(env::current_exe()?, &files.binary)?;
    let log = File::create(&files.log)?;
    let way = if ways.len() > 1 {
        "both"
    } else {
        ways[0].name()
    };
    let mut command = Command::new(&files.binary);
    command
        .args(["--way", way, "sleep-watch", "--foreground"])
        .current_dir("/")
        .stdin(Stdio::null())
        .stdout(log.try_clone()?)
        .stderr(log);
    // SAFETY: `setsid` is safe between fork and exec; it takes no memory.
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let child = command.spawn()?;
    fs::write(&files.pid, child.id().to_string())?;
    let started = Instant::now();
    while !files.result.exists() {
        ensure!(
            started.elapsed() < STOP_LIMIT,
            "the watcher wrote no result"
        );
        thread::sleep(Duration::from_millis(100));
    }
    Ok(())
}

/// Ask the watcher to remove its VMs and end.
pub fn stop(report: &mut Report) -> Result<()> {
    let files = Files::new()?;
    if let Some(pid) = files.running()? {
        fs::write(&files.stop, "")?;
        let started = Instant::now();
        while process::is_alive(pid)? {
            ensure!(started.elapsed() < STOP_LIMIT, "the watcher did not end");
            thread::sleep(Duration::from_millis(100));
        }
    }
    let left = process::all_of(&Home::named(HOME)?.msb())?.len();
    let detail = format!("{left} msb processes left");
    report.check(PROBE, None, "stopped", left == 0, &detail);
    show(report, &files)
}

/// The watcher itself.
pub fn watch(ways: &[Way]) -> Result<()> {
    let files = Files::new()?;
    let home = Home::named(HOME)?;
    let mut sockets = Vec::new();
    let mut watched = Vec::new();
    for &way in ways {
        let socket = HostSocket::bind_in(&files.sockets)?;
        let mut spec = VmSpec::product(way, socket.path());
        spec.max_duration = WATCH_LIFE + DAY;
        watched.push(Watched::new(way, vm::open(way, &home)?.start(&spec)?)?);
        sockets.push(socket);
    }
    let mut journal = Journal::new(&files)?;
    for item in &watched {
        journal.add(item.way, &item.answers("before any sleep"))?;
    }
    let mut last = Reading::now()?;
    let first = last;
    let mut sleeps = 0;
    while last.always.saturating_sub(first.always) < WATCH_LIFE
        && sleeps < MOST_SLEEPS
        && !files.stop.exists()
    {
        thread::sleep(TICK);
        let now = Reading::now()?;
        let slept = now.slept_since(last);
        last = now;
        if let Some(slept) = slept {
            sleeps += 1;
            last = after_sleep(&mut journal, &watched, sleeps, slept)?;
        }
        journal.beat(sleeps)?;
    }
    for item in watched {
        // A thread that still waits for a hung VM keeps it; its lifetime ends it.
        if let Ok(vm) = Arc::try_unwrap(item.vm) {
            vm.destroy()?;
        }
    }
    journal.finish(sleeps)
}

/// Check at once, then again after 90 s awake without another sleep.
fn after_sleep(
    journal: &mut Journal,
    watched: &[Watched],
    number: usize,
    slept: Duration,
) -> Result<Reading> {
    journal.note(&format!(
        "sleep {number}: the Mac slept {:.0} s",
        slept.as_secs_f64()
    ))?;
    for item in watched {
        let finding = item.answers(&format!("sleep {number}, right after"));
        journal.add(item.way, &finding)?;
    }
    let mut settling = Reading::now()?;
    let mut last = settling;
    while last.awake.saturating_sub(settling.awake) < SETTLE {
        thread::sleep(TICK);
        let now = Reading::now()?;
        if let Some(slept) = now.slept_since(last) {
            journal.note(&format!(
                "sleep {number}: slept again for {:.0} s, the 90 s start again",
                slept.as_secs_f64()
            ))?;
            settling = now;
        }
        last = now;
    }
    for item in watched {
        let finding = item.clock_is_right(&format!("sleep {number}, 90 s later"), 0.0);
        journal.add(item.way, &finding)?;
    }
    Ok(last)
}

/// The result file: a status line, then everything seen.
struct Journal {
    path: PathBuf,
    started: String,
    lines: Vec<String>,
    beat: Instant,
}

impl Journal {
    fn new(files: &Files) -> Result<Self> {
        let mut journal = Self {
            path: files.result.clone(),
            started: date()?,
            lines: Vec::new(),
            beat: Instant::now(),
        };
        journal.note(&format!("the watcher runs as PID {}", std_process::id()))?;
        Ok(journal)
    }

    fn note(&mut self, text: &str) -> Result<()> {
        self.lines.push(format!("{} {text}", date()?));
        self.write(&format!("waiting since {}", self.started))
    }

    fn add(&mut self, way: Way, finding: &Finding) -> Result<()> {
        let result = if finding.ok { "PASS" } else { "FAIL" };
        let Finding { target, detail, .. } = finding;
        self.note(&format!("{} | {target} | {result} | {detail}", way.name()))
    }

    fn beat(&mut self, sleeps: usize) -> Result<()> {
        if self.beat.elapsed() >= HEARTBEAT {
            self.beat = Instant::now();
            self.write(&format!(
                "waiting since {}, {sleeps} sleeps seen, alive at {}",
                self.started,
                date()?
            ))?;
        }
        Ok(())
    }

    fn finish(&mut self, sleeps: usize) -> Result<()> {
        self.write(&format!("ended at {}, {sleeps} sleeps seen", date()?))
    }

    fn write(&self, status: &str) -> Result<()> {
        let next = self.path.with_extension("new");
        fs::write(&next, format!("{status}\n{}\n", self.lines.join("\n")))?;
        Ok(fs::rename(next, &self.path)?)
    }
}

pub fn date() -> Result<String> {
    let output = process::run_ok(
        Command::new("/bin/date")
            .arg("-u")
            .arg("+%Y-%m-%dT%H:%M:%SZ"),
    )?;
    Ok(output.stdout.trim().to_owned())
}

/// Control: a simulated jump, then VMs that are not well.
pub fn control(report: &mut Report, ways: &[Way]) -> Result<()> {
    let now = Reading::now()?;
    let awake = Reading {
        always: now.always + CONTROL_JUMP,
        awake: now.awake + CONTROL_JUMP,
    };
    let asleep = Reading {
        always: now.always + CONTROL_JUMP,
        ..now
    };
    let quiet = awake.slept_since(now);
    let jump = asleep.slept_since(now);
    let mut check = |target: &str, ok: bool, seen: Option<Duration>| {
        report.check(PROBE, None, target, ok, &format!("{seen:?}"));
    };
    check("control: an hour awake is no sleep", quiet.is_none(), quiet);
    check(
        "control: a simulated sleep of an hour is seen",
        jump == Some(CONTROL_JUMP),
        jump,
    );
    for &way in ways {
        unwell(report, way)?;
    }
    Ok(())
}

fn unwell(report: &mut Report, way: Way) -> Result<()> {
    let home = Home::main()?;
    let socket = HostSocket::bind()?;
    let vm = vm::open(way, &home)?.start(&VmSpec::product(way, socket.path()))?;
    let pid = vm.pid()?.context("no process holds the VM")?;
    let watched = Watched::new(way, vm)?;
    let mut add = |finding: Finding| {
        let Finding { target, ok, detail } = finding;
        report.check(PROBE, Some(way), &target, ok, &detail);
    };
    add(watched.answers("control, a well VM"));
    add(watched.clock_is_right("control, a well VM", 0.0));
    let hour = CONTROL_JUMP.as_secs_f64();
    add(watched.clock_is_right("control, the Mac's clock an hour ahead", hour));
    process::signal(pid, libc::SIGSTOP)?;
    add(watched.answers("control, a frozen VM"));
    process::signal(pid, libc::SIGKILL)?;
    add(watched.answers("control, a killed VM"));
    if let Ok(vm) = Arc::try_unwrap(watched.vm) {
        vm.destroy()?;
    }
    Ok(())
}
