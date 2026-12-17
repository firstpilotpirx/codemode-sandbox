//! Unit tests of the errors.

use std::io;

use ::microsandbox::MicrosandboxError;

use crate::core::application::port_errors::SandboxError;

#[test]
fn the_reason_is_kept() {
    let library = SandboxError::from(MicrosandboxError::Runtime("no room".to_owned()));
    let system = SandboxError::from(io::Error::other("no right"));

    assert!(library.to_string().contains("no room"));
    assert!(system.to_string().contains("no right"));
}
