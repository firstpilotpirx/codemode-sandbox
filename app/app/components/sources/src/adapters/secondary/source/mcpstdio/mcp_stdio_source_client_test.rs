use std::{collections::BTreeMap, time::Duration};

use super::{
    FunctionCallValueObject, JsonTextValueObject, Kind, McpStdioSourceClient, SourceService,
    SourceSettingsValueObject, WaitingTimeValueObject,
};
use crate::core::domain::{
    function_id_value_object::FunctionIdValueObject,
    source_name_value_object::SourceNameValueObject,
};

fn source() -> SourceSettingsValueObject {
    SourceSettingsValueObject {
        name: SourceNameValueObject::try_from("jira".to_owned()).unwrap(),
        program: "no-such-program".to_owned(),
        arguments: Vec::new(),
        environment: BTreeMap::new(),
        environment_from: BTreeMap::new(),
        call_timeout: Duration::from_secs(1),
    }
}

fn call(arguments: &str) -> FunctionCallValueObject {
    FunctionCallValueObject {
        id: FunctionIdValueObject::from("jira.get_issue".to_owned()),
        arguments: JsonTextValueObject::from_checked(arguments.to_owned()),
        waiting_time: WaitingTimeValueObject::for_start(Duration::from_secs(1)),
    }
}

#[tokio::test]
async fn a_source_that_cannot_start_fails_the_call() {
    let client = McpStdioSourceClient::new(BTreeMap::new());

    let error = client.call(&source(), call("{}")).await.unwrap_err();

    assert_eq!(error.kind, Kind::SourceUnavailable);
    assert_eq!(
        error.to_string(),
        "jira.get_issue: source \"jira\" did not start: command not found: no-such-program"
    );
}

#[tokio::test]
async fn wrong_arguments_never_reach_the_source() {
    let client = McpStdioSourceClient::new(BTreeMap::new());

    let error = client.call(&source(), call("[]")).await.unwrap_err();

    assert_eq!(error.kind, Kind::InvalidArguments);
}

#[tokio::test]
async fn after_closing_no_source_starts() {
    let client = McpStdioSourceClient::new(BTreeMap::new());
    client.close().await;

    let error = client.call(&source(), call("{}")).await.unwrap_err();

    assert!(error.message.ends_with("the program ends"), "{error}");
}
