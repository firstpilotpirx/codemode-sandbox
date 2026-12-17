use std::collections::BTreeMap;

use serde::Deserialize;

/// The settings file, entry for entry.
#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SettingsRecord {
    #[serde(default)]
    pub(super) limits: LimitsRecord,
    #[serde(default)]
    pub(super) sources: Vec<SourceRecord>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct LimitsRecord {
    pub(super) timeout_seconds: Option<u64>,
    pub(super) max_timeout_seconds: Option<u64>,
    pub(super) result_bytes: Option<u64>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct SourceRecord {
    pub(super) name: String,
    pub(super) command: Vec<String>,
    #[serde(default)]
    pub(super) env: BTreeMap<String, String>,
    #[serde(default)]
    pub(super) env_from: BTreeMap<String, String>,
    pub(super) call_timeout_seconds: Option<u64>,
}

impl std::fmt::Debug for SourceRecord {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SourceRecord")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
#[path = "settings_record_test.rs"]
mod settings_record_test;
