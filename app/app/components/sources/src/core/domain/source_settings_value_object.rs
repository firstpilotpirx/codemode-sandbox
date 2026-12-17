use std::{collections::BTreeMap, fmt, time::Duration};

use super::source_name_value_object::SourceNameValueObject;

/// One source as the settings describe it.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct SourceSettingsValueObject {
    pub(crate) name: SourceNameValueObject,
    pub(crate) program: String,
    pub(crate) arguments: Vec<String>,
    /// Variables with their values.
    pub(crate) environment: BTreeMap<String, String>,
    /// Variables with the name of the host's variable that holds their value.
    pub(crate) environment_from: BTreeMap<String, String>,
    pub(crate) call_timeout: Duration,
}

impl fmt::Debug for SourceSettingsValueObject {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("SourceSettingsValueObject")
            .field("name", &self.name)
            .field("program", &self.program)
            .field("environment", &self.environment.keys())
            .field("environment_from", &self.environment_from.keys())
            .field("call_timeout", &self.call_timeout)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
#[path = "source_settings_value_object_test.rs"]
mod source_settings_value_object_test;
