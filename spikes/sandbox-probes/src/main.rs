//! Probes of microsandbox for the change `sandbox-probes`.
//!
//! Each probe prints one line per check and exits non-zero when a line says FAIL.

mod all;
mod awake;
mod clock;
mod clone;
mod deny;
mod hello;
mod home;
mod killed;
#[cfg(feature = "library")]
mod library;
mod listeners;
mod probe1;
mod probe2;
mod probe3;
mod probe4;
mod probe5;
mod probe6;
mod probe7;
mod probe8;
mod process;
mod program;
mod project;
mod report;
mod runtime;
mod setup;
mod stats;
mod vm;
mod watch;

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand, ValueEnum};

use crate::report::Report;
use crate::vm::Way;

#[derive(Parser)]
#[command(about = "Probes of microsandbox on this Mac")]
struct Cli {
    /// Which way starts the VM.
    #[arg(long, global = true, value_enum, default_value_t = WayChoice::Both)]
    way: WayChoice,
    /// Run against a condition that must fail; the probe then prints FAIL.
    #[arg(long, global = true)]
    control: bool,
    #[command(subcommand)]
    command: Command,
}

#[derive(Clone, Copy, ValueEnum)]
enum WayChoice {
    Library,
    Program,
    Both,
}

#[derive(Clone, Subcommand)]
enum Command {
    /// Every probe in order, from an empty home; a FAIL does not stop the next.
    All {
        /// Also write every line to this file.
        #[arg(long)]
        output: Option<PathBuf>,
        /// Then run every control; there FAIL lines are wanted.
        #[arg(long)]
        with_controls: bool,
        /// Run only this probe, by its command name; repeat it for more.
        #[arg(long)]
        only: Vec<String>,
    },
    /// Download the v0.8.5 runtime, check its SHA-256 and unpack it.
    Setup,
    /// Print a line from Python in a VM.
    Hello,
    /// Probe 7: the runtime from a plain download, in new empty folders.
    Download,
    /// Probe 1: nothing in the VM gets out.
    Network,
    /// Probe 2: the one channel to the Mac.
    Channel,
    /// Probe 3: a project copy without its secrets (library way only).
    Folder,
    /// Probe 4: covering a secret inside the VM leaks it (library way only).
    Cover,
    /// Probe 5: start time and memory.
    Time,
    /// Probe 6: what 100 VMs and a killed host program leave behind.
    Cleanup,
    /// Probe 8: licenses, advisories, duplicate crates, build time and size.
    Dependencies,
    /// Probe 6: start a watcher that checks the VMs after the Mac slept, or
    /// show what the running one has seen.
    SleepWatch {
        /// End the watcher and remove its VMs.
        #[arg(long)]
        stop: bool,
        #[arg(long, hide = true)]
        foreground: bool,
    },
    /// The host program that `cleanup` kills.
    #[command(hide = true)]
    Hold {
        kind: killed::Kind,
        lifetime_seconds: u64,
    },
}

impl WayChoice {
    fn ways(self) -> Vec<Way> {
        match self {
            Self::Library => vec![Way::Library],
            Self::Program => vec![Way::Program],
            Self::Both => vec![Way::Library, Way::Program],
        }
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let ways = cli.way.ways();
    let mut report = Report::default();
    let outcome = match cli.command {
        Command::All {
            output,
            with_controls,
            only,
        } => output
            .map_or(Ok(()), |path| report.save_to(&path))
            .and_then(|()| all::run(&mut report, &ways, with_controls, &only)),
        Command::Dependencies => probe8::run(&mut report, &ways, cli.control),
        Command::Setup => setup::run(&mut report, cli.control),
        Command::Hello => hello::run(&mut report, &ways),
        Command::Download => probe7::run(&mut report, &ways, cli.control),
        Command::Network => probe1::run(&mut report, &ways, cli.control),
        Command::Channel => probe2::run(&mut report, &ways, cli.control),
        Command::Folder => probe3::run(&mut report, &ways, cli.control),
        Command::Cover => probe4::run(&mut report, &ways, cli.control),
        Command::Time => probe5::run(&mut report, &ways, cli.control),
        Command::Cleanup => probe6::run(&mut report, &ways, cli.control),
        Command::SleepWatch { stop: true, .. } => watch::stop(&mut report),
        Command::SleepWatch {
            foreground: true, ..
        } => watch::watch(&ways),
        Command::SleepWatch { .. } if cli.control => watch::control(&mut report, &ways),
        Command::SleepWatch { .. } => watch::start(&mut report, &ways),
        Command::Hold {
            kind,
            lifetime_seconds,
        } => killed::hold(kind, lifetime_seconds),
    };
    if let Err(error) = outcome {
        report.fail("run", None, "unexpected error", &format!("{error:#}"));
    }
    report.exit_code()
}
