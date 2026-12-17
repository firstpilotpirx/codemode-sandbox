use std::ops::Range;

use toml_edit::{Document, Item, Key, TableLike};

/// Finds the line of an entry of the settings file.
pub(super) struct SettingsLocation<'text> {
    text: &'text str,
    document: &'text Document<&'text str>,
}

impl<'text> SettingsLocation<'text> {
    pub(super) fn new(text: &'text str, document: &'text Document<&'text str>) -> Self {
        Self { text, document }
    }

    pub(super) fn of_limit(&self, entry: &str) -> Option<usize> {
        let limits = self.document.get("limits")?.as_table_like()?;
        self.line_of_key(limits, entry)
    }

    /// The line of an entry of the source at `index`; of the source itself when it has no such entry.
    pub(super) fn of_source(&self, index: usize, entry: &str) -> Option<usize> {
        let source = self.source(index)?;
        self.line_of_key(source, entry)
            .or_else(|| self.line_of_key(source, "name"))
    }

    /// The line of one variable in the source's `env`.
    pub(super) fn of_variable(&self, index: usize, variable: &str) -> Option<usize> {
        let environment = self.environment(index)?;
        self.line_of_key(environment, variable)
            .or_else(|| self.of_source(index, "env"))
    }

    fn environment(&self, index: usize) -> Option<&dyn TableLike> {
        self.source(index)?.get("env")?.as_table_like()
    }

    fn source(&self, index: usize) -> Option<&dyn TableLike> {
        self.document.get("sources")?.get(index)?.as_table_like()
    }

    fn line_of_key(&self, table: &dyn TableLike, key: &str) -> Option<usize> {
        let (key, value) = table.get_key_value(key)?;
        let place = place_of(key, value)?;
        Some(line_of(self.text, &place))
    }
}

fn place_of(key: &Key, value: &Item) -> Option<Range<usize>> {
    key.span().or_else(|| value.span())
}

/// The line a place in the text is on, counted from 1.
pub(super) fn line_of(text: &str, place: &Range<usize>) -> usize {
    let before = text.as_bytes().iter().take(place.start);
    before.filter(|byte| **byte == b'\n').count() + 1
}

#[cfg(test)]
#[path = "settings_location_test.rs"]
mod settings_location_test;
