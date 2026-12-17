use super::{PreparationStepEnum, RuntimeVersionsValueObject};

#[test]
fn each_fetching_step_has_its_version() {
    let versions = RuntimeVersionsValueObject {
        runtime: "microsandbox 0.8.5".to_owned(),
        image: "Python 3.14.11".to_owned(),
    };
    let named = [
        PreparationStepEnum::VmRuntime,
        PreparationStepEnum::PythonImage,
        PreparationStepEnum::TestScript,
    ]
    .map(|step| versions.of(step));
    assert_eq!(
        named,
        [Some("microsandbox 0.8.5"), Some("Python 3.14.11"), None]
    );
}
