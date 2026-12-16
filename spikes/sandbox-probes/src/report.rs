//! One line per check: `probe | way | target | result | detail`, where the
//! result is PASS, FAIL, NUMBER or NOT CHECKED.

use std::fs::File;
use std::io::Write as _;
use std::path::Path;
use std::process::ExitCode;

use anyhow::{Context, Result};

use crate::home;
use crate::vm::Way;

#[derive(Default)]
pub struct Report {
    failed: bool,
    lines: usize,
    /// Holds every line too, when set.
    file: Option<File>,
}

impl Report {
    pub fn save_to(&mut self, path: &Path) -> Result<()> {
        let file = File::create(path).with_context(|| format!("create {}", path.display()))?;
        self.file = Some(file);
        Ok(())
    }

    pub fn pass(&mut self, probe: &str, way: Option<Way>, target: &str, detail: &str) {
        self.line(probe, way, target, "PASS", detail);
    }

    pub fn fail(&mut self, probe: &str, way: Option<Way>, target: &str, detail: &str) {
        self.failed = true;
        self.line(probe, way, target, "FAIL", detail);
    }

    pub fn number(&mut self, probe: &str, way: Option<Way>, target: &str, value: &str) {
        self.line(probe, way, target, "NUMBER", value);
    }

    pub fn not_checked(&mut self, probe: &str, target: &str, why: &str) {
        self.line(probe, None, target, "NOT CHECKED", why);
    }

    /// PASS when `ok`, else FAIL.
    pub fn check(&mut self, probe: &str, way: Option<Way>, target: &str, ok: bool, detail: &str) {
        if ok {
            self.pass(probe, way, target, detail);
        } else {
            self.fail(probe, way, target, detail);
        }
    }

    /// Run a control: its FAIL lines are wanted, and only their absence counts.
    pub fn control(&mut self, name: &str, run: impl FnOnce(&mut Self) -> Result<()>) {
        let before = std::mem::take(&mut self.failed);
        let outcome = run(self);
        let seen = std::mem::replace(&mut self.failed, before);
        let target = format!("the control of {name} prints FAIL");
        match outcome {
            Ok(()) => self.check("control", None, &target, seen, &seen.to_string()),
            Err(error) => self.fail("control", None, &target, &format!("{error:#}")),
        }
    }

    /// A run that printed no line proves nothing, so it fails too.
    pub fn exit_code(&self) -> ExitCode {
        if self.failed || self.lines == 0 {
            ExitCode::FAILURE
        } else {
            ExitCode::SUCCESS
        }
    }

    fn line(&mut self, probe: &str, way: Option<Way>, target: &str, result: &str, detail: &str) {
        self.lines += 1;
        let way = way.map_or("-", Way::name);
        let detail = home::redact(detail).replace('\n', " / ");
        let line = format!("{probe} | {way} | {target} | {result} | {detail}");
        println!("{line}");
        if let Some(file) = &mut self.file
            && let Err(error) = writeln!(file, "{line}")
        {
            self.failed = true;
            eprintln!("could not write the output file: {error}");
        }
    }
}
