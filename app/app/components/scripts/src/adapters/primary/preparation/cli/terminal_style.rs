//! How much a terminal can show.

use std::collections::BTreeMap;

use owo_colors::{AnsiColors, OwoColorize};

/// What the output may hold besides plain text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerminalStyle {
    pub is_colored: bool,
    /// A line may be written again while its step works.
    pub is_live: bool,
}

impl TerminalStyle {
    /// The style for an output, from the variables of the program: `NO_COLOR`, `FORCE_COLOR` and
    /// `TERM`.
    #[must_use]
    pub fn of(is_terminal: bool, variables: &BTreeMap<String, String>) -> Self {
        let is_dumb = variables.get("TERM").is_some_and(|name| name == "dumb");
        let is_live = is_terminal && !is_dumb;
        Self {
            is_colored: is_colored(is_live, variables),
            is_live,
        }
    }

    pub(super) fn good(self, text: &str) -> String {
        self.painted(text, AnsiColors::Green)
    }

    /// The text as the mark of a failure.
    #[must_use]
    pub fn bad(self, text: &str) -> String {
        self.painted(text, AnsiColors::Red)
    }

    /// The text as the place of a file.
    #[must_use]
    pub fn path(self, text: &str) -> String {
        self.painted(text, AnsiColors::Cyan)
    }

    fn painted(self, text: &str, color: AnsiColors) -> String {
        if self.is_colored {
            text.color(color).to_string()
        } else {
            text.to_owned()
        }
    }
}

fn is_colored(is_live: bool, variables: &BTreeMap<String, String>) -> bool {
    let wants_plain = is_set("NO_COLOR", variables);
    is_set("FORCE_COLOR", variables) || (is_live && !wants_plain)
}

fn is_set(name: &str, variables: &BTreeMap<String, String>) -> bool {
    variables.get(name).is_some_and(|value| !value.is_empty())
}

#[cfg(test)]
#[path = "terminal_style_test.rs"]
mod terminal_style_test;
