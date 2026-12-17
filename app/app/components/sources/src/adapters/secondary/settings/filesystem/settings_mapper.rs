use std::{
    collections::{BTreeMap, BTreeSet},
    time::Duration,
};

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
    let document = document_from(text)?;
    let location = SettingsLocation::new(text, &document);
    checked(record_from(text)?, &location)
}

fn document_from(text: &str) -> Result<Document<&str>, SettingsTextMistake> {
    Document::parse(text).map_err(|error| unreadable(text, &error, error.message().to_owned()))
}

fn record_from(text: &str) -> Result<SettingsRecord, SettingsTextMistake> {
    toml_edit::de::from_str(text)
        .map_err(TomlError::from)
        .map_err(|error| unreadable(text, &error, explained(error.message())))
}

fn unreadable(text: &str, error: &TomlError, problem: String) -> SettingsTextMistake {
    SettingsTextMistake {
        line: error.span().map(|place| line_of(text, &place)),
        problem,
    }
}

fn checked(
    record: SettingsRecord,
    location: &SettingsLocation<'_>,
) -> Result<SettingsValueObject, SettingsTextMistake> {
    let limits = limits_from(&record.limits, location)?;
    let sources = sources_from(record.sources, location)?;
    Ok(SettingsValueObject { limits, sources })
}

/// The reader's message in the words of the program, without the value it quotes.
fn explained(message: &str) -> String {
    unknown_entry(message)
        .or_else(|| missing_entry(message))
        .unwrap_or_else(|| wrong_value(message))
}

fn unknown_entry(message: &str) -> Option<String> {
    let mut quoted = quoted_in(message.strip_prefix("unknown field")?);
    let unknown = quoted.next().unwrap_or_default();
    let known: Vec<&str> = quoted.collect();
    Some(format!(
        "unknown entry `{unknown}`\n  known here: {}",
        known.join(", ")
    ))
}

fn missing_entry(message: &str) -> Option<String> {
    let mut quoted = quoted_in(message.strip_prefix("missing field")?);
    Some(format!(
        "missing entry `{}`",
        quoted.next().unwrap_or_default()
    ))
}

fn wrong_value(message: &str) -> String {
    message.rsplit_once(EXPECTED).map_or_else(
        || "wrong value".to_owned(),
        |(_, expected)| format!("wrong value{EXPECTED}{expected}"),
    )
}

fn quoted_in(message: &str) -> impl Iterator<Item = &str> {
    message.split('`').skip(1).step_by(2)
}

fn limits_from(
    record: &LimitsRecord,
    location: &SettingsLocation<'_>,
) -> Result<LimitsValueObject, SettingsTextMistake> {
    refuse_zero_limits(record, location)?;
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

fn refuse_zero_limits(
    record: &LimitsRecord,
    location: &SettingsLocation<'_>,
) -> Result<(), SettingsTextMistake> {
    [
        ("timeout_seconds", record.timeout_seconds),
        ("max_timeout_seconds", record.max_timeout_seconds),
        ("result_bytes", record.result_bytes),
    ]
    .into_iter()
    .try_for_each(|(entry, value)| refuse_zero(entry, value, location.of_limit(entry)))
}

fn sources_from(
    records: Vec<SourceRecord>,
    location: &SettingsLocation<'_>,
) -> Result<Vec<SourceSettingsValueObject>, SettingsTextMistake> {
    let mut names = BTreeSet::new();
    records
        .into_iter()
        .enumerate()
        .map(|(index, record)| new_source_from(index, record, &mut names, location))
        .collect()
}

fn new_source_from(
    index: usize,
    record: SourceRecord,
    names: &mut BTreeSet<SourceNameValueObject>,
    location: &SettingsLocation<'_>,
) -> Result<SourceSettingsValueObject, SettingsTextMistake> {
    let source = source_from(index, record, location)?;
    if !names.insert(source.name.clone()) {
        return Err(SettingsTextMistake {
            line: location.of_source(index, "name"),
            problem: format!("a second source `{}`", source.name),
        });
    }
    Ok(source)
}

fn source_from(
    index: usize,
    record: SourceRecord,
    location: &SettingsLocation<'_>,
) -> Result<SourceSettingsValueObject, SettingsTextMistake> {
    let name = name_from(index, &record, location)?;
    refuse_unusable_entries(index, &record, location)?;
    let mut command = record.command.into_iter();
    let seconds = record
        .call_timeout_seconds
        .unwrap_or(DEFAULT_CALL_TIMEOUT_SECONDS);
    Ok(SourceSettingsValueObject {
        name,
        program: command.next().unwrap_or_default(),
        arguments: command.collect(),
        environment: record.env,
        environment_from: record.env_from,
        call_timeout: Duration::from_secs(seconds),
    })
}

fn name_from(
    index: usize,
    record: &SourceRecord,
    location: &SettingsLocation<'_>,
) -> Result<SourceNameValueObject, SettingsTextMistake> {
    SourceNameValueObject::try_from(record.name.clone()).map_err(|error| SettingsTextMistake {
        line: location.of_source(index, "name"),
        problem: error.to_string(),
    })
}

fn refuse_unusable_entries(
    index: usize,
    record: &SourceRecord,
    location: &SettingsLocation<'_>,
) -> Result<(), SettingsTextMistake> {
    let waiting = "call_timeout_seconds";
    refuse_empty_command(&record.command, location.of_source(index, "command"))?;
    refuse_zero(
        waiting,
        record.call_timeout_seconds,
        location.of_source(index, waiting),
    )?;
    refuse_keys(index, &record.env, location)
}

fn refuse_empty_command(
    command: &[String],
    line: Option<usize>,
) -> Result<(), SettingsTextMistake> {
    if command.is_empty() {
        let problem = "`command` is empty".to_owned();
        return Err(SettingsTextMistake { line, problem });
    }
    Ok(())
}

fn refuse_keys(
    index: usize,
    environment: &BTreeMap<String, String>,
    location: &SettingsLocation<'_>,
) -> Result<(), SettingsTextMistake> {
    if let Some(variable) = environment.keys().find(|name| looks_like_a_key(name)) {
        return Err(SettingsTextMistake {
            line: location.of_variable(index, variable),
            problem: way_to_give_a_key(variable),
        });
    }
    Ok(())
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
