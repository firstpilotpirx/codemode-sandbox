//! Prepares this Mac and tells the user how it went.

use std::fmt::{self, Debug, Formatter};
use std::sync::Arc;

use super::setup_screen::SetupScreen;
use super::setup_text::{failure, ready};
use crate::core::application::prepare_runtime_use_case::{
    PreparationOutcomeEnum, PrepareRuntimeUseCase,
};

/// The command `setup`.
pub struct SetupCommand {
    use_case: PrepareRuntimeUseCase,
    screen: Arc<SetupScreen>,
    settings_path: String,
}

impl SetupCommand {
    /// `screen` is the one the use case reports to; `settings_path` is shown as it is.
    #[must_use]
    pub const fn new(
        use_case: PrepareRuntimeUseCase,
        screen: Arc<SetupScreen>,
        settings_path: String,
    ) -> Self {
        Self {
            use_case,
            screen,
            settings_path,
        }
    }

    /// Whether scripts can run now.
    pub async fn execute(&self) -> bool {
        let outcome = self.use_case.execute().await;
        match &outcome {
            Ok(outcome) => self.print_success(*outcome),
            Err(error) => self.screen.print_failure(&failure(error)),
        }
        outcome.is_ok()
    }

    fn print_success(&self, outcome: PreparationOutcomeEnum) {
        let style = self.screen.style();
        let text = if outcome == PreparationOutcomeEnum::AlreadyReady {
            format!(
                "{} Everything is already there, nothing downloaded\n",
                style.good("✓")
            )
        } else {
            ready(&style.path(&self.settings_path))
        };
        self.screen.print(&text);
    }
}

impl Debug for SetupCommand {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SetupCommand")
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
#[path = "setup_command_test.rs"]
mod setup_command_test;
