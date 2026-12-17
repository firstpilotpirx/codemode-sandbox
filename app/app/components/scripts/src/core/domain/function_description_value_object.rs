//! How a function is called from a Python script.

use crate::core::domain::function_id_value_object::is_python_name;
use crate::core::domain::function_value_object::FunctionValueObject;
use crate::core::domain::python_type_value_object::PythonTypeValueObject;
use crate::core::domain::schema_value_object::{SchemaValueObject, quoted};

const ANY_PARAMETERS: &str = "**parameters: Any";

/// How many references may stand between a function and its parameters.
const MAX_REFERENCES: usize = 8;

/// One parameter of a function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParameterDescriptionValueObject {
    pub name: String,
    pub type_text: String,
    pub is_required: bool,
    /// What the source says about it, on one line.
    pub meaning: String,
    /// How to pass it when Python cannot write its name, such as `**{"page-size": 5}`.
    pub call_form: Option<String>,
    /// The source's own text where the type does not say it all.
    pub original: Option<String>,
}

/// Everything a script's author needs to call a function.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FunctionDescriptionValueObject {
    pub signature: String,
    pub text: String,
    pub parameters: Vec<ParameterDescriptionValueObject>,
    /// The source's own text when its parameters have no names to list.
    pub parameters_original: Option<String>,
    /// The source's own text about the answer where the signature does not say it all.
    pub answer_original: Option<String>,
}

impl FunctionDescriptionValueObject {
    #[must_use]
    pub fn of(function: &FunctionValueObject) -> Self {
        let root = function.parameters.as_ref();
        let named = root.map(resolved).filter(|schema| has_known_names(schema));
        let parameters = match (root, named) {
            (Some(root), Some(schema)) => parameters_of(schema, root),
            (Some(_) | None, _) => Vec::new(),
        };
        let takes = if named.is_some() {
            parameter_list(&parameters)
        } else {
            ANY_PARAMETERS.to_owned()
        };
        let answer = function
            .answer
            .as_ref()
            .map(|schema| PythonTypeValueObject::from_schema(schema, schema));
        let gives = answer.as_ref().map_or("Any", |answer| answer.text.as_str());
        Self {
            signature: format!("{}({takes}) -> {gives}", function.id.python_path()),
            text: function.description.trim().to_owned(),
            parameters_original: root.filter(|_| named.is_none()).map(ToString::to_string),
            answer_original: answer.and_then(|answer| answer.original),
            parameters,
        }
    }
}

impl ParameterDescriptionValueObject {
    fn new(
        name: &str,
        schema: &SchemaValueObject,
        root: &SchemaValueObject,
        is_required: bool,
    ) -> Self {
        let python = PythonTypeValueObject::from_schema(schema, root);
        let meaning = schema
            .member("description")
            .and_then(SchemaValueObject::text)
            .unwrap_or_default();
        Self {
            name: name.to_owned(),
            is_required,
            meaning: meaning.split_whitespace().collect::<Vec<_>>().join(" "),
            call_form: (!is_python_name(name))
                .then(|| format!("**{{{}: {}}}", quoted(name), example_of(&python.text))),
            type_text: python.text,
            original: python.original,
        }
    }
}

/// The schema itself, or what its reference leads to.
fn resolved(root: &SchemaValueObject) -> &SchemaValueObject {
    (0..MAX_REFERENCES).fold(root, |schema, _| {
        schema
            .member("$ref")
            .and_then(SchemaValueObject::text)
            .and_then(|reference| root.at(reference))
            .unwrap_or(schema)
    })
}

/// Whether the schema lists its parameters, be it none.
fn has_known_names(schema: &SchemaValueObject) -> bool {
    let is_object = schema.member("type").and_then(SchemaValueObject::text) == Some("object");
    let is_open = ["$ref", "anyOf", "oneOf", "allOf"]
        .iter()
        .any(|other| schema.member(other).is_some());
    schema.member("properties").is_some() || is_object && !is_open
}

/// Those Python can name first; in both parts the required ones first.
fn parameters_of(
    schema: &SchemaValueObject,
    root: &SchemaValueObject,
) -> Vec<ParameterDescriptionValueObject> {
    let required: Vec<&str> = schema
        .member("required")
        .map(SchemaValueObject::items)
        .unwrap_or_default()
        .iter()
        .filter_map(SchemaValueObject::text)
        .collect();
    let mut parameters: Vec<_> = schema
        .member("properties")
        .map(SchemaValueObject::members)
        .unwrap_or_default()
        .iter()
        .map(|(name, value)| {
            let is_required = required.contains(&name.as_str());
            ParameterDescriptionValueObject::new(name, value, root, is_required)
        })
        .collect();
    parameters.sort_by_key(|parameter| (parameter.call_form.is_some(), !parameter.is_required));
    parameters
}

fn parameter_list(parameters: &[ParameterDescriptionValueObject]) -> String {
    let (mapped, named): (Vec<_>, Vec<_>) = parameters
        .iter()
        .partition(|parameter| parameter.call_form.is_some());
    let mut parts: Vec<String> = named
        .iter()
        .map(|parameter| {
            let default = if parameter.is_required { "" } else { " = ..." };
            format!("{}: {}{default}", parameter.name, parameter.type_text)
        })
        .collect();
    if !mapped.is_empty() {
        let members: Vec<_> = mapped
            .iter()
            .map(|parameter| format!("{}: {}", quoted(&parameter.name), parameter.type_text))
            .collect();
        parts.push(format!("**{{{}}}", members.join(", ")));
    }
    parts.join(", ")
}

fn example_of(type_text: &str) -> &str {
    match type_text {
        "int" => "5",
        "str" => "\"text\"",
        "bool" => "True",
        _ => "...",
    }
}

#[cfg(test)]
#[path = "function_description_value_object_test.rs"]
mod function_description_value_object_test;
