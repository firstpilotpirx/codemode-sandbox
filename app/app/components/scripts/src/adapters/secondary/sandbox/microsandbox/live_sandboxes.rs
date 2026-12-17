//! The VMs this program has at the moment.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use ::microsandbox::Sandbox;

use crate::adapters::secondary::sandbox::microsandbox::slot_lock::SlotLock;
use crate::core::application::port_errors::SandboxError;

/// A VM with the slot it stands in.
pub(crate) struct LiveSandbox {
    pub(crate) vm: Sandbox,
    pub(crate) slot: SlotLock,
}

/// Every live VM by its slot, until the program ends.
#[derive(Default)]
pub(crate) struct LiveSandboxes {
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    is_closed: bool,
    by_slot: HashMap<u32, LiveSandbox>,
}

impl LiveSandboxes {
    pub(crate) fn require_open(&self) -> Result<(), SandboxError> {
        if self.state().is_closed {
            return Err(SandboxError::Closed);
        }
        Ok(())
    }

    /// Gives the VM back when the program began to end meanwhile.
    pub(crate) fn add(&self, live: LiveSandbox) -> Option<LiveSandbox> {
        let mut state = self.state();
        if state.is_closed {
            return Some(live);
        }
        state.by_slot.insert(live.slot.number(), live)
    }

    pub(crate) fn vm(&self, slot: u32) -> Option<Sandbox> {
        self.state().by_slot.get(&slot).map(vm_of)
    }

    pub(crate) fn remove(&self, slot: u32) -> Option<LiveSandbox> {
        self.state().by_slot.remove(&slot)
    }

    /// Takes no more VMs and gives those that live away.
    pub(crate) fn close(&self) -> Vec<LiveSandbox> {
        let mut state = self.state();
        state.is_closed = true;
        state.by_slot.drain().map(live_of).collect()
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn live_of(entry: (u32, LiveSandbox)) -> LiveSandbox {
    entry.1
}

fn vm_of(live: &LiveSandbox) -> Sandbox {
    live.vm.clone()
}

#[cfg(test)]
#[path = "live_sandboxes_test.rs"]
mod live_sandboxes_test;
