use std::fmt;

/// The name of a source, as a script writes it after `sdk.`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct SourceNameValueObject(String);

/// A name a script could not write.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("a source name holds only letters, digits and `_`, and does not start with a digit")]
pub(crate) struct InvalidSourceNameError;

impl SourceNameValueObject {
    pub(crate) fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for SourceNameValueObject {
    type Error = InvalidSourceNameError;

    fn try_from(name: String) -> Result<Self, Self::Error> {
        if name.starts_with(may_start) && name.chars().all(may_follow) {
            Ok(Self(name))
        } else {
            Err(InvalidSourceNameError)
        }
    }
}

fn may_start(character: char) -> bool {
    character == '_' || character.is_ascii_alphabetic()
}

fn may_follow(character: char) -> bool {
    character == '_' || character.is_ascii_alphanumeric()
}

impl fmt::Display for SourceNameValueObject {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
#[path = "source_name_value_object_test.rs"]
mod source_name_value_object_test;
