//! The gateway to the sources, with a real source behind it.

#[path = "../../sources/tests/support/mod.rs"]
mod sources_support;

use std::time::Duration;

use scripts::{
    CallErrorKindEnum, FunctionCallValueObject, FunctionsGatewayClient, FunctionsService,
};
use sources_support::{TestSources, source_entry, test_source};

const TIME_LEFT: Duration = Duration::from_secs(10);

fn call(function: &str, arguments: &str) -> FunctionCallValueObject {
    FunctionCallValueObject {
        function: function.to_owned(),
        arguments: arguments.to_owned(),
    }
}

#[tokio::test]
async fn lists_and_calls_the_functions_of_a_source() {
    let sources =
        TestSources::new(&source_entry("github", &test_source().unwrap(), ""), &[]).unwrap();
    let functions = FunctionsGatewayClient::new(sources.gateway.clone());

    let catalog = functions.list().await.unwrap();
    let found = catalog
        .functions
        .iter()
        .find(|function| function.id.as_str() == "github.tree")
        .unwrap();
    let parameters = found.parameters.as_ref().unwrap();
    assert!(parameters.at("#/$defs/node").is_some(), "{parameters}");

    let answer = functions
        .call(&call("github.page", "{\"page-size\":5}"), TIME_LEFT)
        .await
        .unwrap();
    assert_eq!(answer, "{\"page-size\":5}");

    let refusal = functions
        .call(&call("github.fail", "{\"message\":\"no\"}"), TIME_LEFT)
        .await
        .unwrap_err();
    assert_eq!(refusal.kind, CallErrorKindEnum::Refused);
    assert_eq!(refusal.to_string(), "github.fail: no");
    sources.gateway.close().await;
}

#[tokio::test]
async fn reads_the_limits_again_at_each_question() {
    let sources = TestSources::new("[limits]\ntimeout_seconds = 5\n", &[]).unwrap();
    let functions = FunctionsGatewayClient::new(sources.gateway.clone());

    assert_eq!(
        functions.read_limits().await.unwrap().time_limit,
        Duration::from_secs(5)
    );

    sources
        .write_settings("[limits]\ntimeout_secs = 5\n")
        .unwrap();
    let mistake = functions.read_limits().await.unwrap_err();
    assert!(
        mistake.to_string().contains("line 2: unknown entry"),
        "{mistake}"
    );
}
