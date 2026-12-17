//! Shows the steps of `setup` while they work.

use std::fmt::{self, Debug, Formatter};
use std::io::Write;
use std::sync::{Mutex, MutexGuard, PoisonError};

use super::setup_text::{FailureText, fetched, label, success};
use super::terminal_style::TerminalStyle;
use crate::core::application::preparation_progress_service::PreparationProgressService;
use crate::core::domain::preparation_step_enum::PreparationStepEnum;

/// Wide enough for every line that is written again.
const LIVE_WIDTH: usize = 40;

/// The output of `setup`.
pub struct SetupScreen {
    style: TerminalStyle,
    state: Mutex<ScreenState>,
}

struct ScreenState {
    output: Box<dyn Write + Send>,
    /// The line that is written again while its step works; empty when there is none.
    live_line: String,
    failed_step: Option<PreparationStepEnum>,
}

impl ScreenState {
    /// Writes the text at once. A closed output must not stop the preparation.
    fn write(&mut self, text: &str) {
        self.output.write_all(text.as_bytes()).ok();
        self.output.flush().ok();
    }

    fn rewrite_live_line(&mut self, line: String) {
        if self.live_line != line {
            self.write(&format!("\r{line:LIVE_WIDTH$}"));
            self.live_line = line;
        }
    }

    fn erase_live_line(&mut self) {
        if !self.live_line.is_empty() {
            self.write(&format!("\r{:LIVE_WIDTH$}\r", ""));
            self.live_line.clear();
        }
    }
}

impl SetupScreen {
    #[must_use]
    pub fn new(output: Box<dyn Write + Send>, style: TerminalStyle) -> Self {
        Self {
            style,
            state: Mutex::new(ScreenState {
                output,
                live_line: String::new(),
                failed_step: None,
            }),
        }
    }

    /// Writes the whole text.
    pub(super) fn print(&self, text: &str) {
        self.state().write(text);
    }

    /// Writes the failed step with its reason.
    pub(super) fn print_failure(&self, failure: &FailureText) {
        let mut state = self.state();
        let step = state.failed_step.map(label).unwrap_or_default();
        let mark = self.style.bad("✗");
        let mut lines = vec![format!("{mark} {step}{}", failure.reason)];
        lines.extend(failure.details.iter().map(|detail| format!("  {detail}")));
        state.write(&format!("{}\n{}\n", lines.join("\n"), failure.advice));
    }

    pub(super) const fn style(&self) -> TerminalStyle {
        self.style
    }

    fn show_live(&self, step: PreparationStepEnum, text: &str) {
        if self.style.is_live {
            let line = format!("  {}{text}", label(step));
            self.state().rewrite_live_line(line);
        }
    }

    fn state(&self) -> MutexGuard<'_, ScreenState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl PreparationProgressService for SetupScreen {
    fn started(&self, step: PreparationStepEnum) {
        self.show_live(step, "…");
    }

    fn fetched(&self, step: PreparationStepEnum, bytes: u64, total: Option<u64>) {
        self.show_live(step, &fetched(bytes, total));
    }

    fn succeeded(&self, step: PreparationStepEnum, version: Option<&str>) {
        let mark = self.style.good("✓");
        let line = format!("{mark} {}{}\n", label(step), success(step, version));
        let mut state = self.state();
        state.erase_live_line();
        state.write(&line);
    }

    fn failed(&self, step: PreparationStepEnum) {
        let mut state = self.state();
        state.erase_live_line();
        state.failed_step = Some(step);
    }
}

impl Debug for SetupScreen {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SetupScreen")
            .field("style", &self.style)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
#[path = "setup_screen_test.rs"]
mod setup_screen_test;
