use std::sync::Arc;

use super::super::mod_test::Paper;
use super::super::terminal_style::TerminalStyle;
use super::{PrepareRuntimeUseCase, SetupCommand, SetupScreen};
use crate::core::application::mod_test::{FakeHost, run_now};
use crate::core::application::port_errors::SandboxError;

fn run(host: FakeHost) -> (bool, String) {
    let host = Arc::new(host);
    let paper = Paper::default();
    let style = TerminalStyle {
        is_colored: false,
        is_live: false,
    };
    let screen = Arc::new(SetupScreen::new(Box::new(paper.clone()), style));
    let use_case = PrepareRuntimeUseCase::new(host.clone(), host, screen.clone());
    let command = SetupCommand::new(use_case, screen, "settings.toml".to_owned());
    (run_now(command.execute()), paper.text())
}

#[test]
fn a_ready_mac_hears_that_nothing_was_downloaded() {
    let (is_ready, text) = run(FakeHost::default());

    assert!(is_ready);
    assert_eq!(text, "✓ Everything is already there, nothing downloaded\n");
}

#[test]
fn a_failed_step_makes_the_command_fail() {
    let (is_ready, text) = run(FakeHost {
        is_ready: false,
        create: Err(SandboxError::Unusable("no image".to_owned())),
        ..FakeHost::default()
    });

    assert!(!is_ready);
    assert_eq!(
        text,
        [
            "✓ VM runtime     microsandbox 0.8.5, hash checked",
            "✗ Python image   the sandbox could not be used: no image",
            "Scripts cannot run yet. Try again.",
            ""
        ]
        .join("\n")
    );
}
