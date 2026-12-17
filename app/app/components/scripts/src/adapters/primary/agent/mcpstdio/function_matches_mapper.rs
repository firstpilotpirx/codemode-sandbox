//! What the agent reads after a search.

use super::sources_text::{no_sources_text, unavailable_text};
use crate::core::application::search_functions_use_case::FunctionMatchesValueObject;
use crate::core::domain::function_value_object::FunctionValueObject;

const GAP: usize = 3;

pub(super) fn matches_text(
    words: &str,
    matches: &FunctionMatchesValueObject,
    settings_path: &str,
) -> String {
    if matches.has_no_sources {
        return no_sources_text(settings_path);
    }
    let found = if matches.functions.is_empty() {
        nothing_text(words, &matches.connected)
    } else {
        lines(&matches.functions)
    };
    found + &unavailable_text(&matches.unavailable)
}

fn nothing_text(words: &str, connected: &[String]) -> String {
    let sources = if connected.is_empty() {
        "none".to_owned()
    } else {
        connected.join(", ")
    };
    format!("No function matches \"{words}\". Connected sources: {sources}.")
}

fn lines(functions: &[FunctionValueObject]) -> String {
    let names = functions.iter().map(|function| function.id.as_str().len());
    let width = names.max().unwrap_or_default() + GAP;
    let lines: Vec<_> = functions
        .iter()
        .map(|function| line(function, width))
        .collect();
    lines.join("\n")
}

fn line(function: &FunctionValueObject, width: usize) -> String {
    let name = function.id.as_str();
    format!("{name:width$}{}", function.summary())
        .trim_end()
        .to_owned()
}

#[cfg(test)]
#[path = "function_matches_mapper_test.rs"]
mod function_matches_mapper_test;
