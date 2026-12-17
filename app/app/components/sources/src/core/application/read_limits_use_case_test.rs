use std::sync::Arc;

use super::ReadLimitsUseCase;
use crate::core::{
    application::settings_repository::MockSettingsRepository,
    domain::{
        limits_value_object::LimitsValueObject, settings_mistake_error::SettingsMistakeError,
        settings_value_object::SettingsValueObject,
    },
};
use crate::lib_test::immediate;

#[test]
fn the_limits_are_those_of_the_settings() {
    let limits = LimitsValueObject::from_settings(Some(5), Some(10), Some(100)).unwrap();
    let mut settings = MockSettingsRepository::new();
    settings.expect_read().return_once(move || {
        Ok(SettingsValueObject {
            limits,
            sources: Vec::new(),
        })
    });

    let read = immediate(ReadLimitsUseCase::new(Arc::new(settings)).execute());

    assert_eq!(read, Ok(limits));
}

#[test]
fn a_mistake_in_the_settings_is_passed_on() {
    let mistake = SettingsMistakeError("a mistake".to_owned());
    let mut settings = MockSettingsRepository::new();
    let returned = mistake.clone();
    settings.expect_read().return_once(move || Err(returned));

    let read = immediate(ReadLimitsUseCase::new(Arc::new(settings)).execute());

    assert_eq!(read, Err(mistake));
}
