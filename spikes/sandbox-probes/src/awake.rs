//! Probe 6, third part: is a VM well after the Mac slept?

use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result, anyhow, ensure};

use crate::clock;
use crate::home::redact;
use crate::process::{self, Output};
use crate::vm::{USER, Vm, Way};

/// A VM that says nothing for this long does not answer.
const ANSWER_LIMIT: Duration = Duration::from_secs(30);
const CLOCK_LIMIT_SECONDS: f64 = 2.0;

/// One watched VM; shared with the thread that waits for its answer.
pub struct Watched {
    pub way: Way,
    pub vm: Arc<Box<dyn Vm>>,
    /// `msb exec` quietly starts a dead VM again, so an answer counts only
    /// from the process that was there at the start.
    pid: u32,
}

/// One check: its name, whether it passed, and what was seen.
pub struct Finding {
    pub target: String,
    pub ok: bool,
    pub detail: String,
}

impl Watched {
    pub fn new(way: Way, vm: Box<dyn Vm>) -> Result<Self> {
        Ok(Self {
            way,
            pid: vm.pid()?.context("no process holds the VM")?,
            vm: Arc::new(vm),
        })
    }

    /// Does the VM answer, and how far is its clock from the Mac's?
    pub fn answers(&self, when: &str) -> Finding {
        let offset = self.offset(0.0);
        Finding {
            target: format!("{when}: the VM answers"),
            ok: offset.is_ok(),
            detail: match offset {
                Ok(offset) => format!("its clock is {offset:+.2} s from the Mac's"),
                Err(error) => redact(&format!("{error:#}")),
            },
        }
    }

    /// `shift` moves the Mac's clock for a control run.
    pub fn clock_is_right(&self, when: &str, shift: f64) -> Finding {
        let offset = self.offset(shift);
        Finding {
            target: format!("{when}: the VM's clock is within {CLOCK_LIMIT_SECONDS} s"),
            ok: offset
                .as_ref()
                .is_ok_and(|offset| offset.abs() <= CLOCK_LIMIT_SECONDS),
            detail: match offset {
                Ok(offset) => format!("{offset:+.2} s from the Mac's"),
                Err(error) => redact(&format!("{error:#}")),
            },
        }
    }

    /// Seconds the VM's clock is ahead of the Mac's. The VM read it somewhere
    /// between the two readings of the Mac, so it is compared with the middle.
    fn offset(&self, shift: f64) -> Result<f64> {
        ensure!(process::is_alive(self.pid)?, "the VM's process is gone");
        let before = clock::wall_seconds()?;
        let output = self.ask()?;
        let after = clock::wall_seconds()?;
        ensure!(
            process::is_alive(self.pid)?,
            "another VM gave the answer: the first one is gone"
        );
        let inside: f64 = output
            .stdout
            .trim()
            .parse()
            .with_context(|| format!("exit {}: {}", output.code, output.stderr.trim()))?;
        Ok(inside - f64::midpoint(before, after) - shift)
    }

    fn ask(&self) -> Result<Output> {
        let (answer, answered) = mpsc::channel();
        let vm = Arc::clone(&self.vm);
        thread::spawn(move || {
            let _ =
                answer.send(vm.exec(USER, &["python", "-c", "import time; print(time.time())"]));
        });
        answered
            .recv_timeout(ANSWER_LIMIT)
            .map_err(|_| anyhow!("no answer in {} s", ANSWER_LIMIT.as_secs()))?
    }
}
