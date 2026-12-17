use super::super::mod_test::Paper;
use super::{
    FailureText, PreparationProgressService, PreparationStepEnum, SetupScreen, TerminalStyle,
};

const MIB: u64 = 1024 * 1024;
const LIVE: TerminalStyle = TerminalStyle {
    is_colored: false,
    is_live: true,
};
const PLAIN: TerminalStyle = TerminalStyle {
    is_colored: false,
    is_live: false,
};

fn failure() -> FailureText {
    FailureText {
        reason: "no".to_owned(),
        details: vec!["more".to_owned()],
        advice: "Try again.",
    }
}

#[test]
fn a_live_line_is_written_again_only_when_its_text_changed() {
    let paper = Paper::default();
    let screen = SetupScreen::new(Box::new(paper.clone()), LIVE);
    let step = PreparationStepEnum::VmRuntime;

    screen.started(step);
    for bytes in [12 * MIB, 12 * MIB + 1, 13 * MIB] {
        screen.fetched(step, bytes, Some(60 * MIB));
    }
    screen.succeeded(step, Some("microsandbox 0.8.5"));

    let text = paper.text();
    let lines: Vec<_> = text.split('\r').map(str::trim_end).collect();
    assert_eq!(
        lines,
        [
            "",
            "  VM runtime     …",
            "  VM runtime     12 of 60 MiB",
            "  VM runtime     13 of 60 MiB",
            "",
            "✓ VM runtime     microsandbox 0.8.5, hash checked"
        ]
    );
}

#[test]
fn in_a_pipe_only_finished_steps_are_written() {
    let paper = Paper::default();
    let screen = SetupScreen::new(Box::new(paper.clone()), PLAIN);
    let step = PreparationStepEnum::PythonImage;

    screen.started(step);
    screen.fetched(step, MIB, None);
    screen.succeeded(step, Some("Python 3.14.11"));

    assert_eq!(paper.text(), "✓ Python image   Python 3.14.11\n");
}

#[test]
fn a_failure_stands_beside_the_step_that_failed() {
    let paper = Paper::default();
    let screen = SetupScreen::new(Box::new(paper.clone()), PLAIN);

    screen.failed(PreparationStepEnum::TestScript);
    screen.print_failure(&failure());

    assert_eq!(paper.text(), "✗ Test script    no\n  more\nTry again.\n");
}
