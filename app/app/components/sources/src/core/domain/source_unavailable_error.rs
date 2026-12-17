/// A source that cannot be used, with the reason in a few words.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub(crate) struct SourceUnavailableError(pub(crate) String);

#[cfg(test)]
#[path = "source_unavailable_error_test.rs"]
mod source_unavailable_error_test;
