use std::sync::Arc;

use mockall::Sequence;

use super::ListFunctionsUseCase;
use crate::core::{
    application::{settings_repository::MockSettingsRepository, source_service::MockSourceService},
    domain::{
        settings_mistake_error::SettingsMistakeError, settings_value_object::SettingsValueObject,
        source_functions_value_object::SourceFunctionsValueObject,
        source_name_value_object::SourceNameValueObject,
        source_unavailable_error::SourceUnavailableError,
    },
};
use crate::lib_test::immediate;

#[test]
fn sources_that_left_the_settings_end_before_the_others_are_asked() {
    let offered = vec![SourceFunctionsValueObject {
        source: SourceNameValueObject::try_from("jira".to_owned()).unwrap(),
        functions: Err(SourceUnavailableError("it did not start".to_owned())),
    }];
    let mut settings = MockSettingsRepository::new();
    settings
        .expect_read()
        .return_once(|| Ok(SettingsValueObject::default()));
    let mut order = Sequence::new();
    let mut sources = MockSourceService::new();
    sources
        .expect_keep_only()
        .once()
        .in_sequence(&mut order)
        .return_const(());
    let answer = offered.clone();
    sources
        .expect_functions()
        .once()
        .in_sequence(&mut order)
        .return_once(move |_| answer);

    let listed =
        immediate(ListFunctionsUseCase::new(Arc::new(settings), Arc::new(sources)).execute());

    assert_eq!(listed, Ok(offered));
}

#[test]
fn with_a_mistake_in_the_settings_no_source_is_touched() {
    let mistake = SettingsMistakeError("a mistake".to_owned());
    let mut settings = MockSettingsRepository::new();
    let returned = mistake.clone();
    settings.expect_read().return_once(move || Err(returned));

    let listed = immediate(
        ListFunctionsUseCase::new(Arc::new(settings), Arc::new(MockSourceService::new())).execute(),
    );

    assert_eq!(listed, Err(mistake));
}
