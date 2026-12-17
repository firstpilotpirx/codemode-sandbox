//! What can go wrong behind the ports.

/// The settings cannot be used; the text names the file, the line and the problem.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct SettingsError(pub String);

/// A sandbox could not be used.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SandboxError {
    #[error("the program is ending and runs no new script")]
    Closed,
    #[error("the sandbox could not be used: {0}")]
    Unusable(String),
}

/// The way from a sandbox to the host could not be opened.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("the channel of the sandbox could not be opened: {0}")]
pub struct ChannelError(pub String);

/// The files a sandbox runs with could not be made ready.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum RuntimeFilesError {
    #[error("{file} is not the known file: expected SHA-256 {expected}, got {got}")]
    UnknownFile {
        file: String,
        expected: String,
        got: String,
    },
    #[error("{file} could not be downloaded: {reason}")]
    Download { file: String, reason: String },
    #[error("{path} could not be written: {reason}")]
    Storage { path: String, reason: String },
}

#[cfg(test)]
#[path = "port_errors_test.rs"]
mod port_errors_test;
