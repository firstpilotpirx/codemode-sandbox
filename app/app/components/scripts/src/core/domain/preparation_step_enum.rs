//! The steps of getting ready to run scripts.

/// One step, in the order they are done.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreparationStepEnum {
    VmRuntime,
    PythonImage,
    TestScript,
}

/// What the program needs, named with its versions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeVersionsValueObject {
    /// Such as `microsandbox 0.8.5`.
    pub runtime: String,
    /// Such as `Python 3.14.11`.
    pub image: String,
}

impl RuntimeVersionsValueObject {
    /// What a step brings, when it brings something.
    #[must_use]
    pub fn of(&self, step: PreparationStepEnum) -> Option<&str> {
        [
            (PreparationStepEnum::VmRuntime, &self.runtime),
            (PreparationStepEnum::PythonImage, &self.image),
        ]
        .into_iter()
        .find_map(|(brought_by, version)| (brought_by == step).then_some(version.as_str()))
    }
}

#[cfg(test)]
#[path = "preparation_step_enum_test.rs"]
mod preparation_step_enum_test;
