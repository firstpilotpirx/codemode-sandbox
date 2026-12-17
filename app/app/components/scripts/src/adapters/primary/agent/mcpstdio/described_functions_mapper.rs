//! What the agent reads about the functions it named.

use super::sources_text::{no_sources_text, unavailable_text};
use crate::core::application::describe_functions_use_case::{
    DescribedFunctionsValueObject, UnknownFunctionValueObject,
};
use crate::core::domain::function_description_value_object::{
    FunctionDescriptionValueObject, ParameterDescriptionValueObject,
};
use crate::core::domain::function_id_value_object::FunctionIdValueObject;

const GAP: usize = 2;

/// The descriptions, then the names that do not exist. Only beside such a name the sources that
/// did not start are told, since they may be the reason.
pub(super) fn descriptions_text(
    described: &DescribedFunctionsValueObject,
    settings_path: &str,
) -> String {
    if described.has_no_sources {
        return no_sources_text(settings_path);
    }
    let found = described.found.iter().map(description_text);
    let blocks: Vec<_> = found
        .chain(described.unknown.iter().map(unknown_text))
        .collect();
    let text = blocks.join("\n\n");
    if described.unknown.is_empty() {
        text
    } else {
        text + &unavailable_text(&described.unavailable)
    }
}

fn unknown_text(unknown: &UnknownFunctionValueObject) -> String {
    let closest: Vec<_> = unknown
        .closest
        .iter()
        .map(FunctionIdValueObject::as_str)
        .collect();
    let advice = if closest.is_empty() {
        "Find the name with search_functions.".to_owned()
    } else {
        format!("Closest names: {}", closest.join(", "))
    };
    format!("{} does not exist. {advice}", unknown.name)
}

fn description_text(function: &FunctionDescriptionValueObject) -> String {
    let names = function.parameters.iter().map(name_width);
    let width = names.max().unwrap_or_default() + GAP;
    let mut lines = vec![function.signature.clone()];
    lines.extend(function.text.lines().map(indented));
    for parameter in &function.parameters {
        lines.extend(parameter_lines(parameter, width));
    }
    lines.extend(noted(
        "  parameters, as the source writes them: ",
        function.parameters_original.as_ref(),
    ));
    lines.extend(noted(
        "  answer, as the source writes it: ",
        function.answer_original.as_ref(),
    ));
    lines.join("\n")
}

fn name_width(parameter: &ParameterDescriptionValueObject) -> usize {
    parameter.name.chars().count()
}

fn indented(line: &str) -> String {
    format!("  {line}").trim_end().to_owned()
}

fn parameter_lines(
    parameter: &ParameterDescriptionValueObject,
    width: usize,
) -> impl Iterator<Item = String> {
    let need = if parameter.is_required {
        "required"
    } else {
        "optional"
    };
    let line = format!("{:width$}{need}  {}", parameter.name, parameter.meaning);
    let call_form = noted("    pass it as ", parameter.call_form.as_ref());
    let original = noted("    as the source writes it: ", parameter.original.as_ref());
    [Some(indented(&line)), call_form, original]
        .into_iter()
        .flatten()
}

fn noted(start: &str, text: Option<&String>) -> Option<String> {
    text.map(|text| format!("{start}{text}"))
}

#[cfg(test)]
#[path = "described_functions_mapper_test.rs"]
mod described_functions_mapper_test;
