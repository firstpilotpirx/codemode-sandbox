use std::{collections::BTreeMap, time::Duration};

use super::{SourceProcess, SourceSettingsValueObject, variables_for};
use crate::core::domain::source_name_value_object::SourceNameValueObject;

fn settings(program: &str, arguments: &[&str]) -> SourceSettingsValueObject {
    SourceSettingsValueObject {
        name: SourceNameValueObject::try_from("test".to_owned()).unwrap(),
        program: program.to_owned(),
        arguments: arguments.iter().copied().map(str::to_owned).collect(),
        environment: BTreeMap::from([("LANG".to_owned(), "C".to_owned())]),
        environment_from: BTreeMap::from([("ITS_TOKEN".to_owned(), "HOST_TOKEN".to_owned())]),
        call_timeout: Duration::from_secs(1),
    }
}

fn host(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    let owned = |(name, value): &(&str, &str)| ((*name).to_owned(), (*value).to_owned());
    pairs.iter().map(owned).collect()
}

#[test]
fn a_source_gets_the_common_variables_and_its_own() {
    let host = host(&[
        ("PATH", "/bin"),
        ("LANG", "en"),
        ("HOST_TOKEN", "t"),
        ("OTHER", "o"),
    ]);

    let variables = variables_for(&settings("cat", &[]), &host).unwrap();

    let names: Vec<_> = variables
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();
    assert_eq!(names, [("ITS_TOKEN", "t"), ("LANG", "C"), ("PATH", "/bin")]);
}

#[test]
fn a_variable_the_host_does_not_have_is_named() {
    let error = variables_for(&settings("cat", &[]), &host(&[])).unwrap_err();

    assert_eq!(
        error.to_string(),
        "the variable that `env_from` names for `ITS_TOKEN` is not set"
    );
}

#[tokio::test]
async fn a_process_that_ignores_the_request_to_end_is_ended() {
    let host = host(&[("PATH", "/bin:/usr/bin"), ("HOST_TOKEN", "t")]);
    let stubborn = settings("sh", &["-c", "trap '' TERM; while :; do sleep 1; done"]);
    let (mut process, _pipes) = SourceProcess::start(&stubborn, &host).unwrap();
    assert!(!process.has_ended());

    let ended = tokio::time::timeout(Duration::from_secs(10), process.end()).await;

    assert!(ended.is_ok());
}

#[tokio::test]
async fn the_status_of_an_ended_process_is_told() {
    let host = host(&[("PATH", "/bin:/usr/bin"), ("HOST_TOKEN", "t")]);
    let (mut process, _pipes) =
        SourceProcess::start(&settings("sh", &["-c", "exit 3"]), &host).unwrap();

    let status = process.end_status().await.unwrap();

    assert!(status.contains('3'), "{status}");
    assert!(process.has_ended());
}
