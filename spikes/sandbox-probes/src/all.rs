//! `all`: every probe in order, from an empty home. One that fails does not stop
//! the next.

use std::fs;

use anyhow::{Result, ensure};

use crate::home::Home;
use crate::report::Report;
use crate::runtime::CURRENT;
use crate::vm::{HostSocket, IMAGE, Way};
use crate::{
    hello, probe1, probe2, probe3, probe4, probe5, probe6, probe7, probe8, process, setup, watch,
};

const NAME: &str = "all";

type Run = fn(&mut Report, &[Way], bool) -> Result<()>;

struct Probe {
    name: &'static str,
    run: Run,
    has_control: bool,
    library_only: bool,
}

const fn probe(name: &'static str, run: Run) -> Probe {
    Probe {
        name,
        run,
        has_control: true,
        library_only: false,
    }
}

const fn library_only(name: &'static str, run: Run) -> Probe {
    Probe {
        library_only: true,
        ..probe(name, run)
    }
}

const fn without_control(name: &'static str, run: Run) -> Probe {
    Probe {
        has_control: false,
        ..probe(name, run)
    }
}

const PROBES: [Probe; 10] = [
    probe("setup", |report, _, control| setup::run(report, control)),
    without_control("hello", |report, ways, _| hello::run(report, ways)),
    probe("download", probe7::run),
    probe("network", probe1::run),
    probe("channel", probe2::run),
    library_only("folder", probe3::run),
    library_only("cover", probe4::run),
    without_control("time", probe5::run),
    probe("cleanup", probe6::run),
    probe("dependencies", probe8::run),
];

/// `only` names the probes to run; empty means every one. `setup` always runs.
pub fn run(report: &mut Report, ways: &[Way], with_controls: bool, only: &[String]) -> Result<()> {
    for name in only {
        let known = PROBES.iter().any(|probe| probe.name == name);
        ensure!(known, "no probe is named {name}");
    }
    let wanted: Vec<&Probe> = PROBES
        .iter()
        .filter(|probe| {
            only.is_empty() || probe.name == "setup" || only.iter().any(|name| name == probe.name)
        })
        .collect();
    header(report)?;
    if !only.is_empty() {
        report.not_checked(NAME, "the other probes", "this run has --only");
    }
    empty_home()?;
    for probe in &wanted {
        if probe.library_only && !ways.contains(&Way::Library) {
            report.not_checked(
                probe.name,
                "library way only",
                "the library way is not chosen",
            );
            continue;
        }
        if let Err(error) = (probe.run)(report, ways, false) {
            report.fail(probe.name, None, "unexpected error", &format!("{error:#}"));
        }
    }
    watch::status(report)?;
    if with_controls {
        controls(report, ways, &wanted);
    }
    report.number(NAME, None, "finished", &watch::date()?);
    Ok(())
}

fn controls(report: &mut Report, ways: &[Way], wanted: &[&Probe]) {
    report.number(NAME, None, "controls", "FAIL lines are wanted from here on");
    for probe in wanted {
        let chosen = !probe.library_only || ways.contains(&Way::Library);
        if probe.has_control && chosen {
            report.control(probe.name, |report| (probe.run)(report, ways, true));
        }
    }
    report.control("sleep-watch", |report| watch::control(report, ways));
}

fn header(report: &mut Report) -> Result<()> {
    report.number(NAME, None, "started", &watch::date()?);
    report.number(NAME, None, "machine", &probe5::machine()?);
    let runtime = format!("msb {}, SHA-256 {}", CURRENT.version, CURRENT.sha256);
    report.number(NAME, None, "runtime", &runtime);
    report.number(NAME, None, "image", IMAGE);
    Ok(())
}

/// Empties the main home and its sockets, never the folders of `sleep-watch`.
fn empty_home() -> Result<()> {
    let home = Home::main()?;
    let running = process::all_of(&home.msb())?.len();
    ensure!(running == 0, "{running} msb processes still use this home");
    home.remove()?;
    let sockets = HostSocket::folder()?;
    if sockets.exists() {
        fs::remove_dir_all(sockets)?;
    }
    Ok(())
}
