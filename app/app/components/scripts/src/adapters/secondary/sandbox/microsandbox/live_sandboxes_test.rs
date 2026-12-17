//! Unit tests of the live VMs; the integration test of the service covers real ones.

use super::LiveSandboxes;
use crate::core::application::port_errors::SandboxError;

#[test]
fn nothing_new_is_allowed_after_the_end() {
    let live = LiveSandboxes::default();
    let before = live.require_open();

    let left = live.close();

    assert_eq!(before, Ok(()));
    assert!(left.is_empty());
    assert_eq!(live.require_open(), Err(SandboxError::Closed));
}

#[test]
fn an_empty_slot_has_no_vm() {
    let live = LiveSandboxes::default();

    assert!(live.vm(1).is_none());
    assert!(live.remove(1).is_none());
}
