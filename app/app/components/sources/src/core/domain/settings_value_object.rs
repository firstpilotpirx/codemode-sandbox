use super::{
    limits_value_object::LimitsValueObject, source_settings_value_object::SourceSettingsValueObject,
};

/// Everything the settings file says.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct SettingsValueObject {
    pub(crate) limits: LimitsValueObject,
    pub(crate) sources: Vec<SourceSettingsValueObject>,
}

#[cfg(test)]
#[path = "settings_value_object_test.rs"]
mod settings_value_object_test;
