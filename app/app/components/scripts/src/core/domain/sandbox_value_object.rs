//! The sandbox of one script.

use std::time::Duration;

/// How much longer than its script a sandbox may live, should the program fail to end it.
const SPARE_TIME: Duration = Duration::from_secs(30);

/// What a sandbox is created for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SandboxSpecValueObject {
    pub time_limit: Duration,
}

impl SandboxSpecValueObject {
    /// After this time the sandbox ends by itself.
    #[must_use]
    pub const fn max_duration(&self) -> Duration {
        self.time_limit.saturating_add(SPARE_TIME)
    }
}

/// A sandbox that exists: the slot it took and the socket its script's calls arrive on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SandboxValueObject {
    pub slot: u32,
    pub socket_path: String,
}

impl SandboxValueObject {
    /// The name of the VM in this slot.
    #[must_use]
    pub fn name(&self) -> String {
        format!("cms-{}", self.slot)
    }
}

#[cfg(test)]
#[path = "sandbox_value_object_test.rs"]
mod sandbox_value_object_test;
