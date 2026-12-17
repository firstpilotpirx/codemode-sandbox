//! Trouble with a VM, in the words of the port.

use std::io;

use ::microsandbox::MicrosandboxError;

use crate::core::application::port_errors::SandboxError;

impl From<MicrosandboxError> for SandboxError {
    fn from(error: MicrosandboxError) -> Self {
        Self::Unusable(error.to_string())
    }
}

impl From<io::Error> for SandboxError {
    fn from(error: io::Error) -> Self {
        Self::Unusable(error.to_string())
    }
}

#[cfg(test)]
#[path = "sandbox_errors_test.rs"]
mod sandbox_errors_test;
