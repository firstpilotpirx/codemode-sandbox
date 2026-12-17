/// JSON text that an adapter has already checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct JsonTextValueObject(String);

impl JsonTextValueObject {
    pub(crate) fn from_checked(text: String) -> Self {
        Self(text)
    }

    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }

    pub(crate) fn into_text(self) -> String {
        self.0
    }
}

#[cfg(test)]
#[path = "json_text_value_object_test.rs"]
mod json_text_value_object_test;
