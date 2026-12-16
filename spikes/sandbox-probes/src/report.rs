//! One line per check: `probe | way | target | PASS, FAIL or NUMBER | detail`.

use std::process::ExitCode;

use crate::home;
use crate::vm::Way;

#[derive(Default)]
pub struct Report {
    failed: bool,
    lines: usize,
}

impl Report {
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

    /// PASS when `ok`, else FAIL.
    pub fn check(&mut self, probe: &str, way: Option<Way>, target: &str, ok: bool, detail: &str) {
        if ok {
            self.pass(probe, way, target, detail);
        } else {
            self.fail(probe, way, target, detail);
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
        println!("{probe} | {way} | {target} | {result} | {detail}");
    }
}
