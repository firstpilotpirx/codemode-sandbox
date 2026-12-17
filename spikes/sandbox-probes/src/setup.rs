//! `setup`: the v0.8.5 runtime in the probes' own `MSB_HOME`.

use anyhow::Result;

use crate::home::Home;
use crate::report::Report;
use crate::runtime::{self, CURRENT, Release};

const PROBE: &str = "setup";
const WRONG_SHA256: &str = "0000000000000000000000000000000000000000000000000000000000000000";

pub fn run(report: &mut Report, control: bool) -> Result<()> {
    if control {
        return wrong_hash(report);
    }
    let home = Home::main()?;
    if let Err(error) = runtime::install(CURRENT, &home) {
        report.fail(PROBE, None, "SHA-256 and unpack", &format!("{error:#}"));
        return Ok(());
    }
    report.pass(PROBE, None, "SHA-256 and unpack", CURRENT.sha256);
    let version = runtime::installed_version(&home)?;
    let ok = version.ends_with(CURRENT.version);
    report.check(PROBE, None, "msb --version", ok, &version);
    Ok(())
}

/// Must print FAIL for the hash and leave the runtime folder empty.
fn wrong_hash(report: &mut Report) -> Result<()> {
    let home = Home::named("x")?;
    home.remove()?;
    let wrong = Release {
        sha256: WRONG_SHA256,
        ..CURRENT
    };
    match runtime::install(wrong, &home) {
        Ok(()) => report.pass(PROBE, None, "control: wrong SHA-256", "it was accepted"),
        Err(error) => {
            report.fail(PROBE, None, "control: wrong SHA-256", &format!("{error:#}"));
        }
    }
    let empty = home.is_empty()?;
    let detail = if empty { "empty" } else { "not empty" };
    report.check(PROBE, None, "control: runtime folder", empty, detail);
    home.remove()
}
