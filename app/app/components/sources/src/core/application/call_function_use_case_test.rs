use std::{collections::BTreeMap, sync::Arc, time::Duration};

use mockall::predicate::{always, eq};

use super::{
    CallFunctionUseCase, FunctionCallErrorKindEnum, FunctionCallValueObject, FunctionIdValueObject,
    JsonTextValueObject, WaitingTimeValueObject,
};
use crate::core::{
    application::{settings_repository::MockSettingsRepository, source_service::MockSourceService},
    domain::{
        settings_mistake_error::SettingsMistakeError, settings_value_object::SettingsValueObject,
        source_name_value_object::SourceNameValueObject,
        source_settings_value_object::SourceSettingsValueObject,
    },
};
use crate::lib_test::immediate;

const CALL_TIMEOUT: Duration = Duration::from_secs(30);
const TIME_LEFT: Duration = Duration::from_secs(120);

fn settings_with_github() -> MockSettingsRepository {
    let github = SourceSettingsValueObject {
        name: SourceNameValueObject::try_from("github".to_owned()).unwrap(),
        program: "github-mcp-server".to_owned(),
        arguments: Vec::new(),
        environment: BTreeMap::new(),
        environment_from: BTreeMap::new(),
        call_timeout: CALL_TIMEOUT,
    };
    let mut settings = MockSettingsRepository::new();
    settings.expect_read().return_once(|| {
        Ok(SettingsValueObject {
            sources: vec![github],
            ..SettingsValueObject::default()
        })
    });
    settings
}

fn id(text: &str) -> FunctionIdValueObject {
    FunctionIdValueObject::from(text.to_owned())
}

fn json(text: &str) -> JsonTextValueObject {
    JsonTextValueObject::from_checked(text.to_owned())
}

#[test]
fn the_call_goes_to_the_source_of_the_function() {
    let expected = FunctionCallValueObject {
        id: id("github.get_issue"),
        arguments: json("{}"),
        waiting_time: WaitingTimeValueObject::for_call(CALL_TIMEOUT, TIME_LEFT),
    };
    let mut sources = MockSourceService::new();
    sources.expect_keep_only().once().return_const(());
    sources
        .expect_call()
        .once()
        .with(always(), eq(expected))
        .return_once(|_, _| Ok(json("[1]")));

    let answer = immediate(
        CallFunctionUseCase::new(Arc::new(settings_with_github()), Arc::new(sources)).execute(
            id("github.get_issue"),
            json("{}"),
            TIME_LEFT,
        ),
    );

    assert_eq!(answer, Ok(json("[1]")));
}

#[test]
fn a_function_of_no_source_is_unknown() {
    let mut sources = MockSourceService::new();
    sources.expect_keep_only().return_const(());

    let error = immediate(
        CallFunctionUseCase::new(Arc::new(settings_with_github()), Arc::new(sources)).execute(
            id("jira.get_issue"),
            json("{}"),
            TIME_LEFT,
        ),
    )
    .unwrap_err();

    assert_eq!(error.kind, FunctionCallErrorKindEnum::UnknownFunction);
    assert_eq!(error.function, "jira.get_issue");
}

#[test]
fn a_mistake_in_the_settings_fails_the_call() {
    let mut settings = MockSettingsRepository::new();
    settings
        .expect_read()
        .return_once(|| Err(SettingsMistakeError("line 2: a mistake".to_owned())));

    let error =
        immediate(
            CallFunctionUseCase::new(Arc::new(settings), Arc::new(MockSourceService::new()))
                .execute(id("github.get_issue"), json("{}"), TIME_LEFT),
        )
        .unwrap_err();

    assert_eq!(error.kind, FunctionCallErrorKindEnum::Settings);
    assert_eq!(error.message, "line 2: a mistake");
}
