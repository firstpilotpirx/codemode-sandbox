//! Probe 5: start time and memory. Numbers only, so it has no control.

use std::process::Command;
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, ensure};

use crate::home::Home;
use crate::report::Report;
use crate::stats::spread;
use crate::vm::{self, HostSocket, Starter, USER, VmSpec, Way};
use crate::{hello, process};

const PROBE: &str = "probe5";
const RUNS: usize = 20;
/// The VM rests this long before its memory is read.
const REST: Duration = Duration::from_secs(1);
/// Python starting Python: its own start time, without the way into the VM.
const PYTHON_START: &str = "import subprocess, sys, time
begin = time.monotonic()
subprocess.run([sys.executable, '-c', 'print(1)'], check=True, capture_output=True)
print((time.monotonic() - begin) * 1000)";

struct Series {
    way: Way,
    detached: bool,
    starter: Box<dyn Starter>,
    cold: Vec<f64>,
    waiting: Vec<f64>,
    python: Vec<f64>,
    resident: Vec<f64>,
    footprint: Vec<f64>,
    /// Memory of the other `msb` processes that stay beside the VM's.
    others: Vec<f64>,
    other_count: usize,
}

pub fn run(report: &mut Report, ways: &[Way], control: bool) -> Result<()> {
    ensure!(!control, "probe 5 gives numbers only and has no control");
    report.number(PROBE, None, "machine", &machine()?);
    let home = Home::main()?;
    let mut all = Vec::new();
    for &way in ways {
        for detached in [false, true] {
            all.push(Series::new(way, detached, &home)?);
        }
    }
    // One round first that does not count: the image and the files get cached.
    for round in 0..=RUNS {
        for series in &mut all {
            series.round(&home, round > 0)?;
        }
    }
    for series in &mut all {
        series.print(report);
    }
    Ok(())
}

impl Series {
    fn new(way: Way, detached: bool, home: &Home) -> Result<Self> {
        Ok(Self {
            way,
            detached,
            starter: vm::open(way, home)?,
            cold: Vec::new(),
            waiting: Vec::new(),
            python: Vec::new(),
            resident: Vec::new(),
            footprint: Vec::new(),
            others: Vec::new(),
            other_count: 0,
        })
    }

    fn round(&mut self, home: &Home, counts: bool) -> Result<()> {
        let socket = HostSocket::bind()?;
        let mut spec = VmSpec::product(self.way, socket.path());
        spec.detached = self.detached;

        let started = Instant::now();
        let vm = self.starter.start(&spec)?;
        let first = hello::say(&*vm)?;
        let cold = milliseconds(started);
        ensure!(hello::is_hello(&first), "{}", hello::show(&first));

        thread::sleep(REST);
        let pid = vm.pid()?.context("no process holds the VM")?;
        let (resident, footprint) = process::memory_mib(pid)?;
        let mut others = 0.0;
        let mut other_count = 0;
        for (other, _) in process::all_of(&home.msb())? {
            if other != pid {
                others += process::memory_mib(other)?.1;
                other_count += 1;
            }
        }

        let started = Instant::now();
        let second = hello::say(&*vm)?;
        let waiting = milliseconds(started);
        ensure!(hello::is_hello(&second), "{}", hello::show(&second));
        let python = vm.exec(USER, &["python", "-c", PYTHON_START])?;
        vm.destroy()?;

        if counts {
            self.cold.push(cold);
            self.waiting.push(waiting);
            self.python.push(python.stdout.trim().parse()?);
            self.resident.push(resident);
            self.footprint.push(footprint);
            self.others.push(others);
            self.other_count = other_count;
        }
        Ok(())
    }

    fn print(&mut self, report: &mut Report) {
        let kind = if self.detached {
            "detached"
        } else {
            "attached"
        };
        let way = Some(self.way);
        let mut line = |what: &str, values: &mut [f64], unit: &str| {
            let target = format!("{kind}: {what}");
            report.number(PROBE, way, &target, &spread(values, unit));
        };
        line("cold start to Python output", &mut self.cold, "ms");
        line("waiting VM to Python output", &mut self.waiting, "ms");
        line("Python's own start inside the VM", &mut self.python, "ms");
        line("waiting, resident memory", &mut self.resident, "MiB");
        line("waiting, footprint", &mut self.footprint, "MiB");
        let others = format!(
            "footprint of the {} other msb processes that stay",
            self.other_count
        );
        line(&others, &mut self.others, "MiB");
    }
}

fn milliseconds(since: Instant) -> f64 {
    since.elapsed().as_secs_f64() * 1000.0
}

/// The Mac model and system version, as D6 asks.
pub fn machine() -> Result<String> {
    let version = process::run_ok(Command::new("/usr/bin/sw_vers").arg("-productVersion"))?;
    Ok(format!(
        "{}, {}, {} bytes of memory, macOS {}, load {} at the start",
        system_value("hw.model")?,
        system_value("machdep.cpu.brand_string")?,
        system_value("hw.memsize")?,
        version.stdout.trim(),
        load()?
    ))
}

/// The load of the Mac over 1, 5 and 15 minutes.
pub fn load() -> Result<String> {
    system_value("vm.loadavg")
}

fn system_value(name: &str) -> Result<String> {
    let answer = process::run_ok(Command::new("/usr/sbin/sysctl").args(["-n", name]))?;
    Ok(answer.stdout.trim().to_owned())
}
