use super::{LimitsValueObject, SettingsValueObject};

#[test]
fn without_a_file_there_are_usual_limits_and_no_source() {
    let settings = SettingsValueObject::default();

    assert_eq!(settings.limits, LimitsValueObject::default());
    assert_eq!(settings.sources, []);
}
