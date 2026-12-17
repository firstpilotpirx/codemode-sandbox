use std::{collections::BTreeSet, time::Duration};

use toml_edit::{Document, TomlError};

use super::{
    settings_location::{SettingsLocation, line_of},
    settings_record::{LimitsRecord, SettingsRecord, SourceRecord},
};
use crate::core::domain::{
    limits_value_object::LimitsValueObject, settings_value_object::SettingsValueObject,
    source_name_value_object::SourceNameValueObject,
    source_settings_value_object::SourceSettingsValueObject,
};

const DEFAULT_CALL_TIMEOUT_SECONDS: u64 = 30;
const NAMES_OF_KEYS: [&str; 4] = ["TOKEN", "KEY", "SECRET", "PASSWORD"];
const EXPECTED: &str = ", expected ";

/// What is wrong in the text of the settings, and on which line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct SettingsTextMistake {
    pub(super) line: Option<usize>,
    pub(super) problem: String,
}

/// Reads the text of the settings file. No mistake repeats a value of the file.
pub(super) fn settings_from(text: &str) -> Result<SettingsValueObject, SettingsTextMistake> {
    let unreadable = |error: TomlError, problem| SettingsTextMistake {
        line: error.span().map(|place| line_of(text, &place)),
        problem,
    };
    let document = Document::parse(text).map_err(|error| {
        let problem = error.message().to_owned();
        unreadable(error, problem)
    })?;
    let record: SettingsRecord = toml_edit::de::from_str(text).map_err(|error| {
        let problem = explained(error.message());
        unreadable(error.into(), problem)
    })?;

    let location = SettingsLocation::new(text, &document);
    let limits = limits_from(&record.limits, &location)?;
    let mut names = BTreeSet::new();
    let mut sources = Vec::with_capacity(record.sources.len());
    for (index, source) in record.sources.into_iter().enumerate() {
        let source = source_from(index, source, &location)?;
        if !names.insert(source.name.clone()) {
            return Err(SettingsTextMistake {
                line: location.of_source(index, "name"),
                problem: format!("a second source `{}`", source.name),
            });
        }
        sources.push(source);
    }
    Ok(SettingsValueObject { limits, sources })
}

/// The reader's message in the words of the program, without the value it quotes.
fn explained(message: &str) -> String {
    let mut quoted = message.split('`').skip(1).step_by(2);
    if message.starts_with("unknown field") {
        let unknown = quoted.next().unwrap_or_default();
        let known: Vec<&str> = quoted.collect();
        return format!(
            "unknown entry `{unknown}`\n  known here: {}",
            known.join(", ")
        );
    }
    if message.starts_with("missing field") {
        return format!("missing entry `{}`", quoted.next().unwrap_or_default());
    }
    match message.rsplit_once(EXPECTED) {
        Some((_, expected)) => format!("wrong value{EXPECTED}{expected}"),
        None => "wrong value".to_owned(),
    }
}

fn limits_from(
    record: &LimitsRecord,
    location: &SettingsLocation<'_>,
) -> Result<LimitsValueObject, SettingsTextMistake> {
    let entries = [
        ("timeout_seconds", record.timeout_seconds),
        ("max_timeout_seconds", record.max_timeout_seconds),
        ("result_bytes", record.result_bytes),
    ];
    for (entry, value) in entries {
        refuse_zero(entry, value, location.of_limit(entry))?;
    }
    LimitsValueObject::from_settings(
        record.timeout_seconds,
        record.max_timeout_seconds,
        record.result_bytes,
    )
    .map_err(|error| SettingsTextMistake {
        line: location.of_limit("timeout_seconds"),
        problem: error.to_string(),
    })
}

fn source_from(
    index: usize,
    record: SourceRecord,
    location: &SettingsLocation<'_>,
) -> Result<SourceSettingsValueObject, SettingsTextMistake> {
    let name =
        SourceNameValueObject::try_from(record.name).map_err(|error| SettingsTextMistake {
            line: location.of_source(index, "name"),
            problem: error.to_string(),
        })?;
    let mut command = record.command.into_iter();
    let program = command.next().ok_or_else(|| SettingsTextMistake {
        line: location.of_source(index, "command"),
        problem: "`command` is empty".to_owned(),
    })?;
    let waiting = "call_timeout_seconds";
    refuse_zero(
        waiting,
        record.call_timeout_seconds,
        location.of_source(index, waiting),
    )?;
    if let Some(variable) = record.env.keys().find(|name| looks_like_a_key(name)) {
        return Err(SettingsTextMistake {
            line: location.of_variable(index, variable),
            problem: way_to_give_a_key(variable),
        });
    }
    let seconds = record
        .call_timeout_seconds
        .unwrap_or(DEFAULT_CALL_TIMEOUT_SECONDS);
    Ok(SourceSettingsValueObject {
        name,
        program,
        arguments: command.collect(),
        environment: record.env,
        environment_from: record.env_from,
        call_timeout: Duration::from_secs(seconds),
    })
}

fn refuse_zero(
    entry: &str,
    value: Option<u64>,
    line: Option<usize>,
) -> Result<(), SettingsTextMistake> {
    if value == Some(0) {
        let problem = format!("`{entry}` must be at least 1");
        return Err(SettingsTextMistake { line, problem });
    }
    Ok(())
}

fn looks_like_a_key(variable: &str) -> bool {
    let name = variable.to_uppercase();
    NAMES_OF_KEYS.iter().any(|part| name.contains(part))
}

fn way_to_give_a_key(variable: &str) -> String {
    [
        format!("`{variable}` looks like a key"),
        "Keys do not belong in this file. Name the variable that holds it:".to_owned(),
        format!("env_from = {{ {variable} = \"{variable}\" }}"),
    ]
    .join("\n  ")
}

#[cfg(test)]
#[path = "settings_mapper_test.rs"]
mod settings_mapper_test;
