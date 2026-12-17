use std::collections::BTreeMap;

use super::TerminalStyle;

fn style(is_terminal: bool, variables: &[(&str, &str)]) -> (bool, bool) {
    let variables: BTreeMap<_, _> = variables
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect();
    let style = TerminalStyle::of(is_terminal, &variables);
    (style.is_colored, style.is_live)
}

#[test]
fn a_terminal_gets_color_and_a_live_line_and_a_pipe_gets_neither() {
    assert_eq!(style(true, &[]), (true, true));
    assert_eq!(style(false, &[]), (false, false));
}

#[test]
fn no_color_takes_only_the_color_away() {
    assert_eq!(style(true, &[("NO_COLOR", "1")]), (false, true));
    assert_eq!(style(true, &[("NO_COLOR", "")]), (true, true));
}

#[test]
fn a_dumb_terminal_gets_plain_lines() {
    assert_eq!(style(true, &[("TERM", "dumb")]), (false, false));
    assert_eq!(style(true, &[("TERM", "xterm")]), (true, true));
}

#[test]
fn color_can_be_forced() {
    let both = [("FORCE_COLOR", "1"), ("NO_COLOR", "1")];

    assert_eq!(style(false, &both), (true, false));
}

#[test]
fn paints_only_when_colored() {
    let colored = TerminalStyle {
        is_colored: true,
        is_live: false,
    };
    let plain = TerminalStyle {
        is_colored: false,
        is_live: false,
    };

    assert_eq!(plain.good("a") + &plain.bad("b") + &plain.path("c"), "abc");
    assert!(colored.good("a").contains("32m"), "green");
    assert!(colored.bad("b").contains("31m"), "red");
    assert!(colored.path("c").contains("36m"), "cyan");
}
