//! Probes of microsandbox for the change `sandbox-probes`.
//!
//! Each probe prints one line per check and exits non-zero when a line says FAIL.

mod clone;
mod hello;
mod home;
#[cfg(feature = "library")]
mod library;
mod listeners;
mod probe1;
mod probe2;
mod probe3;
mod probe4;
mod probe7;
mod process;
mod program;
mod project;
mod report;
mod runtime;
mod setup;
mod vm;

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

#[derive(Clone, Copy, Subcommand)]
enum Command {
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
        Command::Setup => setup::run(&mut report, cli.control),
        Command::Hello => hello::run(&mut report, &ways),
        Command::Download => probe7::run(&mut report, &ways, cli.control),
        Command::Network => probe1::run(&mut report, &ways, cli.control),
        Command::Channel => probe2::run(&mut report, &ways, cli.control),
        Command::Folder => probe3::run(&mut report, &ways, cli.control),
        Command::Cover => probe4::run(&mut report, &ways, cli.control),
    };
    if let Err(error) = outcome {
        report.fail("run", None, "unexpected error", &format!("{error:#}"));
    }
    report.exit_code()
}
