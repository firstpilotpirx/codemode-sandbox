//! The sandboxes of one Mac; every program on it sees them.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;

use tokio_util::sync::CancellationToken;

use super::fake_host::locked;

/// One sandbox and the files its script left in it.
#[derive(Debug, Default)]
pub(crate) struct FakeSandbox {
    pub(crate) files: BTreeSet<String>,
    /// Set when the sandbox dies.
    pub(crate) lost: CancellationToken,
    /// Its program was killed.
    pub(crate) is_abandoned: bool,
}

/// The sandboxes by their slots.
#[derive(Debug, Default)]
pub(crate) struct FakeMac {
    pub(crate) sandboxes: Mutex<BTreeMap<u32, FakeSandbox>>,
}

impl FakeMac {
    /// Puts a new sandbox into the lowest free slot.
    pub(crate) fn add(&self) -> u32 {
        let mut sandboxes = locked(&self.sandboxes);
        let slot = (1..=u32::MAX)
            .find(|slot| !sandboxes.contains_key(slot))
            .unwrap_or_default();
        sandboxes.insert(slot, FakeSandbox::default());
        slot
    }

    pub(crate) fn remove(&self, slot: u32) {
        locked(&self.sandboxes).remove(&slot);
    }

    pub(crate) fn remove_abandoned(&self) {
        locked(&self.sandboxes).retain(|_, sandbox| !sandbox.is_abandoned);
    }

    /// Set when the sandbox in this slot dies.
    pub(crate) fn lost(&self, slot: u32) -> CancellationToken {
        let sandboxes = locked(&self.sandboxes);
        sandboxes
            .get(&slot)
            .map(|sandbox| sandbox.lost.clone())
            .unwrap_or_default()
    }

    pub(crate) fn write_file(&self, slot: u32, name: &str) {
        if let Some(sandbox) = locked(&self.sandboxes).get_mut(&slot) {
            sandbox.files.insert(name.to_owned());
        }
    }

    pub(crate) fn files(&self, slot: u32) -> Vec<String> {
        let sandboxes = locked(&self.sandboxes);
        sandboxes
            .get(&slot)
            .map(|sandbox| sandbox.files.iter().cloned().collect())
            .unwrap_or_default()
    }
}
