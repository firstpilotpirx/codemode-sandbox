use std::{sync::Arc, time::Duration};

use super::{
    CallFunctionUseCase, CloseSourcesUseCase, ListFunctionsUseCase, ReadLimitsUseCase,
    SettingsMistakeError, SourcesGateway,
};
use crate::core::{
    application::{settings_repository::MockSettingsRepository, source_service::MockSourceService},
    domain::{
        function_call_error_kind_enum::FunctionCallErrorKindEnum,
        settings_value_object::SettingsValueObject,
    },
};

fn gateway(
    settings: impl Fn() -> Result<SettingsValueObject, SettingsMistakeError> + Send + 'static,
) -> SourcesGateway {
    let mut repository = MockSettingsRepository::new();
    repository.expect_read().returning(settings);
    let repository = Arc::new(repository);
    let mut sources = MockSourceService::new();
    sources.expect_keep_only().return_const(());
    sources.expect_functions().returning(|_| Vec::new());
    sources.expect_close().return_const(());
    let sources = Arc::new(sources);
    SourcesGateway::new(
        ReadLimitsUseCase::new(repository.clone()),
        ListFunctionsUseCase::new(repository.clone(), sources.clone()),
        CallFunctionUseCase::new(repository, sources.clone()),
        CloseSourcesUseCase::new(sources),
    )
}

#[tokio::test]
async fn without_settings_there_are_limits_and_no_functions() {
    let gateway = gateway(|| Ok(SettingsValueObject::default()));

    let limits = gateway.read_limits().await.unwrap();
    let list = gateway.list_functions().await.unwrap();
    gateway.close().await;

    assert_eq!(limits.timeout_seconds, 120);
    assert!(list.functions.is_empty() && list.connected.is_empty());
}

#[tokio::test]
async fn a_mistake_in_the_settings_reaches_every_caller() {
    let gateway = gateway(|| Err(SettingsMistakeError("a mistake".to_owned())));

    let limits = gateway.read_limits().await.unwrap_err();
    let list = gateway.list_functions().await.unwrap_err();
    let call = gateway
        .call_function("github.get_issue", "{}", Duration::from_secs(1))
        .await
        .unwrap_err();

    assert_eq!(limits.to_string(), "a mistake");
    assert_eq!(list, limits);
    assert_eq!(call.kind, FunctionCallErrorKindEnum::Settings);
}
