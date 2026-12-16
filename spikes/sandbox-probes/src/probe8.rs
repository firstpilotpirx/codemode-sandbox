//! Probe 8: the dependencies of each way against the product's rules, the clean
//! build time and the size of the program. `rmcp` is in both.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use anyhow::{Context, Result};

use crate::deny::{Offender, Project, in_folder};
use crate::home::Home;
use crate::report::Report;
use crate::vm::Way;
use crate::{probe5, process};

const PROBE: &str = "probe8";
const RUST: &str = "rustc 1.99.0 ";
const BINARY: &str = "release/sandbox-probes";
const MEBIBYTE: f64 = 1024.0 * 1024.0;
const RMCP: &str = "rmcp 3.13.0, default features with client, reqwest, server, transport-child-process, transport-io, transport-streamable-http-client-reqwest";
/// `cargo deny` sees our dependencies only, never what is in the release file.
const RUNTIME: &str = "cargo deny does not see inside the downloaded msb and libkrunfw; the libkrunfw repository names GPL-2.0-only (its Linux kernel) and LGPL-2.1-only, and the release file holds no license text";
/// The same `rmcp` features, but without its default feature `chrono`.
const WITHOUT_CHRONO: &str = r#"[package]
name = "sandbox-probes"
version = "0.0.0"
edition = "2024"
license = "MIT OR Apache-2.0"

[dependencies]
anyhow = "=1.0.105"
clap = { version = "=4.6.10", features = ["derive"] }
libc = "=0.2.191"
rmcp = { version = "=3.13.0", default-features = false, features = [
  "base64",
  "client",
  "macros",
  "reqwest",
  "server",
  "transport-child-process",
  "transport-io",
  "transport-streamable-http-client-reqwest",
] }
serde = { version = "=1.0.230", features = ["derive"] }
serde_json = "=1.0.157"
sha2 = "=0.11.3"

[workspace]
"#;

pub fn run(report: &mut Report, ways: &[Way], control: bool) -> Result<()> {
    if control {
        // Known to fail: the library brings offenders.
        return rules(report, Way::Library, &project(Way::Library), "control: ");
    }
    report.number(PROBE, None, "MCP library in both ways", RMCP);
    let rust = process::run_ok(in_folder("rustc", &folder()).arg("--version"))?;
    let rust = rust.stdout.trim();
    report.check(PROBE, None, "pinned Rust", rust.starts_with(RUST), rust);
    for &way in ways {
        rules(report, way, &project(way), "")?;
        build(report, way)?;
    }
    if ways.contains(&Way::Program) {
        without_chrono(report)?;
    }
    report.number(PROBE, None, "licenses of the runtime", RUNTIME);
    Ok(())
}

fn folder() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn project(way: Way) -> Project {
    Project {
        folder: folder(),
        features: match way {
            Way::Library => &["--no-default-features", "--features", "library"],
            Way::Program => &["--no-default-features"],
        },
    }
}

/// One line per kind of finding; PASS only when there is none.
fn rules(report: &mut Report, way: Way, project: &Project, prefix: &str) -> Result<()> {
    let graph = project.graph()?;
    let packages = graph.count().to_string();
    report.number(PROBE, Some(way), &format!("{prefix}packages"), &packages);
    let offenders = project.offenders()?;
    let show = |offender: &Offender| {
        let versions = offender.versions.iter().map(|version| {
            let direct = graph.brought_by(&offender.krate, version).join(", ");
            format!("{version} from {direct}")
        });
        let versions = versions.collect::<Vec<_>>().join("; ");
        let detail = if offender.detail.is_empty() {
            String::new()
        } else {
            format!(" {}", offender.detail)
        };
        format!("{}{detail} ({versions})", offender.krate)
    };
    for (kind, target) in [
        ("license", "licenses outside the list"),
        ("advisory", "advisories"),
        ("duplicate", "crates in more than one version"),
        ("other", "other findings of cargo deny"),
    ] {
        let found: Vec<String> = offenders
            .iter()
            .filter(|offender| offender.kind == kind)
            .map(show)
            .collect();
        let detail = match found.len() {
            0 => "0".to_owned(),
            count => format!("{count}: {}", found.join(" | ")),
        };
        let target = format!("{prefix}{target}");
        report.check(PROBE, Some(way), &target, found.is_empty(), &detail);
    }
    Ok(())
}

/// A release build in its own empty folder; the sources are fetched before.
fn build(report: &mut Report, way: Way) -> Result<()> {
    let project = project(way);
    let target = Home::named("b")?;
    target.remove()?;
    process::run_ok(project.cargo().args(["fetch", "--locked"]))?;
    let load = probe5::load()?;
    let started = Instant::now();
    process::run_ok(
        project
            .cargo()
            .args(["build", "--release", "--locked", "--target-dir"])
            .arg(target.path())
            .args(project.features),
    )?;
    let seconds = started.elapsed().as_secs_f64();
    let binary = target.path().join(BINARY);
    let full = mebibytes(&binary)?;
    process::run_ok(Command::new("/usr/bin/strip").arg(&binary))?;
    let stripped = mebibytes(&binary)?;
    target.remove()?;
    report.number(
        PROBE,
        Some(way),
        "clean release build",
        &format!("{seconds:.1} s, load {load} at the start"),
    );
    report.number(
        PROBE,
        Some(way),
        "size of these probes as one program",
        &format!("{full:.1} MiB, {stripped:.1} MiB stripped; rmcp is built but not called, so its code is hardly in it"),
    );
    Ok(())
}

fn mebibytes(file: &Path) -> Result<f64> {
    let size = fs::metadata(file)
        .context("no program after the build")?
        .len();
    Ok(size as f64 / MEBIBYTE)
}

/// Whether the program way has a clean set of features to choose.
fn without_chrono(report: &mut Report) -> Result<()> {
    let home = Home::named("c")?;
    home.remove()?;
    fs::create_dir_all(home.path().join("src"))?;
    fs::write(home.path().join("src/main.rs"), "fn main() {}\n")?;
    fs::write(home.path().join("Cargo.toml"), WITHOUT_CHRONO)?;
    for file in ["Cargo.lock", "deny.toml", "rust-toolchain.toml"] {
        fs::copy(folder().join(file), home.path().join(file))?;
    }
    let project = Project {
        folder: home.path().to_owned(),
        features: &[],
    };
    // Drops what is not needed from the copied lock file; changes no version.
    process::run_ok(project.cargo().args(["update", "--workspace", "--offline"]))?;
    rules(report, Way::Program, &project, "rmcp without `chrono`: ")?;
    home.remove()
}
