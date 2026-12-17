use std::{collections::BTreeMap, time::Duration};

use super::{SettingsTextMistake, settings_from};

const HIDDEN: &str = "hidden-value";

fn mistake(text: &str) -> SettingsTextMistake {
    settings_from(text).unwrap_err()
}

fn source_with(entry: &str) -> String {
    format!("[[sources]]\nname = \"github\"\ncommand = [\"server\"]\n{entry}\n")
}

#[test]
fn a_source_is_read_with_the_usual_waiting_time() {
    let text = source_with("env = { HOST = \"h\" }\nenv_from = { GITHUB_TOKEN = \"TOKEN\" }");

    let settings = settings_from(&text).unwrap();

    let source = &settings.sources[0];
    assert_eq!(source.name.as_str(), "github");
    assert_eq!(source.program, "server");
    assert_eq!(source.arguments, Vec::<String>::new());
    assert_eq!(
        source.environment,
        BTreeMap::from([("HOST".to_owned(), "h".to_owned())])
    );
    assert_eq!(source.environment_from["GITHUB_TOKEN"], "TOKEN");
    assert_eq!(source.call_timeout, Duration::from_secs(30));
}

#[test]
fn an_unknown_entry_is_named_with_the_known_ones() {
    let mistake = mistake("[limits]\ntimeout_secs = 5\n");

    assert_eq!(mistake.line, Some(2));
    assert_eq!(
        mistake.problem,
        concat!(
            "unknown entry `timeout_secs`\n",
            "  known here: timeout_seconds, max_timeout_seconds, result_bytes"
        )
    );
}

#[test]
fn a_variable_that_looks_like_a_key_is_refused_without_its_value() {
    for name in ["GITHUB_TOKEN", "api_key", "CLIENT_SECRET", "Db_Password"] {
        let mistake = mistake(&source_with(&format!("env = {{ {name} = \"{HIDDEN}\" }}")));

        assert_eq!(mistake.line, Some(4), "{name}");
        assert_eq!(
            mistake.problem,
            [
                format!("`{name}` looks like a key\n"),
                "  Keys do not belong in this file. Name the variable that holds it:\n".to_owned(),
                format!("  env_from = {{ {name} = \"{name}\" }}"),
            ]
            .concat()
        );
    }
}

#[test]
fn no_mistake_repeats_a_value() {
    let entries = [
        format!("env = \"{HIDDEN}\""),
        format!("env_from = \"{HIDDEN}\""),
        format!("call_timeout_seconds = \"{HIDDEN}\""),
        format!("env_from = {{ GITHUB_TOKEN = [\"{HIDDEN}\"] }}"),
        format!("env = {{ TOKEN = \"{HIDDEN}\" }}"),
        format!("env = {{ A = {HIDDEN} }}"),
        format!("env = {{ A = \"{HIDDEN} }}"),
    ];
    for entry in entries {
        let mistake = mistake(&source_with(&entry));

        assert!(
            !mistake.problem.contains(HIDDEN),
            "{entry}: {}",
            mistake.problem
        );
        assert_eq!(mistake.line, Some(4), "{entry}");
    }
}

#[test]
fn a_wrong_kind_of_value_is_explained() {
    let mistake = mistake("[limits]\nresult_bytes = \"many\"\n");

    assert_eq!(mistake.line, Some(2));
    assert!(
        mistake.problem.starts_with("wrong value, expected "),
        "{}",
        mistake.problem
    );
}

#[test]
fn a_source_without_a_command_is_refused() {
    let missing = mistake("[[sources]]\nname = \"github\"\n");
    let empty = mistake("[[sources]]\nname = \"github\"\ncommand = []\n");

    assert_eq!(missing.problem, "missing entry `command`");
    assert!(missing.line.is_some());
    assert_eq!(
        (empty.line, empty.problem.as_str()),
        (Some(3), "`command` is empty")
    );
}

#[test]
fn two_sources_cannot_share_a_name() {
    let text = source_with("") + &source_with("");

    let mistake = mistake(&text);

    assert_eq!(
        (mistake.line, mistake.problem.as_str()),
        (Some(6), "a second source `github`")
    );
}

#[test]
fn a_source_name_a_script_cannot_write_is_refused() {
    let mistake = mistake("[[sources]]\nname = \"my-source\"\ncommand = [\"a\"]\n");

    assert_eq!(mistake.line, Some(2));
    assert!(
        mistake.problem.contains("letters, digits and `_`"),
        "{}",
        mistake.problem
    );
}

#[test]
fn a_limit_of_zero_or_above_the_maximum_is_refused() {
    let zero = mistake("[limits]\nresult_bytes = 0\n");
    let high = mistake("[limits]\ntimeout_seconds = 700\n");
    let waiting = mistake(&source_with("call_timeout_seconds = 0"));

    assert_eq!(
        (zero.line, zero.problem.as_str()),
        (Some(2), "`result_bytes` must be at least 1")
    );
    assert_eq!(high.line, Some(2));
    assert!(
        high.problem.contains("max_timeout_seconds"),
        "{}",
        high.problem
    );
    assert_eq!(
        (waiting.line, waiting.problem.as_str()),
        (Some(4), "`call_timeout_seconds` must be at least 1")
    );
}
