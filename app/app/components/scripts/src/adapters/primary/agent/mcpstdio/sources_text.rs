//! What the agent reads about sources it cannot use.

use crate::core::domain::function_catalog_value_object::UnavailableSourceValueObject;

const NO_SOURCES: &str = include_str!("no_sources.txt");

/// How to add a first source to the settings file.
pub(super) fn no_sources_text(settings_path: &str) -> String {
    NO_SOURCES.trim_end().replace("{settings}", settings_path)
}

/// A blank line and one line per source, or nothing when every source works.
pub(super) fn unavailable_text(sources: &[UnavailableSourceValueObject]) -> String {
    let lines: Vec<_> = sources.iter().map(unavailable_line).collect();
    if lines.is_empty() {
        String::new()
    } else {
        format!("\n\n{}", lines.join("\n"))
    }
}

fn unavailable_line(source: &UnavailableSourceValueObject) -> String {
    format!(
        "Not available: source \"{}\" did not start: {}",
        source.name, source.reason
    )
}

#[cfg(test)]
#[path = "sources_text_test.rs"]
mod sources_text_test;
