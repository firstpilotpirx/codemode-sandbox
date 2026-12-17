//! The port to whoever watches the preparation.

use crate::core::domain::preparation_step_enum::PreparationStepEnum;

/// Hears how the preparation goes.
pub trait PreparationProgressService: Send + Sync {
    fn started(&self, step: PreparationStepEnum);

    /// The bytes fetched so far, and of how many when that is known.
    fn fetched(&self, step: PreparationStepEnum, bytes: u64, total: Option<u64>);

    /// `version` names what the step brought, when it brought something.
    fn succeeded(&self, step: PreparationStepEnum, version: Option<&str>);

    fn failed(&self, step: PreparationStepEnum);
}
