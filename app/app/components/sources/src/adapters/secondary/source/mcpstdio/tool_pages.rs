use serde_json::Value;

use super::tool_mapper::tool_from;
use crate::core::domain::tool_value_object::ToolValueObject;

const MOST_PAGES: usize = 64;

/// A source's tool list, gathered page by page. It is read entry by entry, so a tool in a form the
/// library does not know hides no other.
#[derive(Debug, Default)]
pub(super) struct ToolPages {
    tools: Vec<ToolValueObject>,
    cursor: Option<String>,
    read: usize,
}

impl ToolPages {
    /// Whether one more page is to be read.
    pub(super) fn goes_on(&self) -> bool {
        self.read == 0 || (self.cursor.is_some() && self.read < MOST_PAGES)
    }

    /// Where the next page starts; nothing for the first one.
    pub(super) fn cursor(&self) -> Option<String> {
        self.cursor.clone()
    }

    pub(super) fn add(&mut self, page: &Value) {
        let entries = page["tools"].as_array().into_iter().flatten();
        self.tools.extend(entries.filter_map(tool_from));
        self.cursor = page["nextCursor"].as_str().map(str::to_owned);
        self.read += 1;
    }

    pub(super) fn into_tools(self) -> Result<Vec<ToolValueObject>, String> {
        if self.cursor.is_some() {
            return Err("its list of functions does not end".to_owned());
        }
        Ok(self.tools)
    }
}

#[cfg(test)]
#[path = "tool_pages_test.rs"]
mod tool_pages_test;
