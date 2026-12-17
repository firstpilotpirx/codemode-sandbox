//! How a function is called from a Python script.

use crate::core::domain::function_id_value_object::is_python_name;
use crate::core::domain::function_value_object::FunctionValueObject;
use crate::core::domain::python_type_value_object::PythonTypeValueObject;
use crate::core::domain::schema_value_object::{SchemaValueObject, quoted};

const ANY_PARAMETERS: &str = "**parameters: Any";

/// The entries that take a schema's members from other schemas.
const COMBINATIONS: [&str; 4] = ["$ref", "anyOf", "oneOf", "allOf"];

/// A value to show for each simple type.
const EXAMPLES: [(&str, &str); 3] = [("int", "5"), ("str", "\"text\""), ("bool", "True")];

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
        let takes = TakenParameters::of(function.parameters.as_ref());
        let gives = function
            .answer
            .as_ref()
            .map_or_else(PythonTypeValueObject::any, PythonTypeValueObject::from_root);
        let path = function.id.python_path();
        Self {
            signature: format!("{path}({}) -> {}", takes.text, gives.text),
            text: function.description.trim().to_owned(),
            parameters: takes.listed,
            parameters_original: takes.original,
            answer_original: gives.original,
        }
    }
}

/// What stands between the brackets of a signature, and what is behind it.
struct TakenParameters {
    text: String,
    listed: Vec<ParameterDescriptionValueObject>,
    /// The source's own text when its parameters have no names to list.
    original: Option<String>,
}

impl TakenParameters {
    fn of(root: Option<&SchemaValueObject>) -> Self {
        root.and_then(Self::named)
            .unwrap_or_else(|| Self::unnamed(root))
    }

    fn named(root: &SchemaValueObject) -> Option<Self> {
        let schema = resolved(root);
        has_known_names(schema).then(|| {
            let listed = parameters_of(schema, root);
            Self {
                text: parameter_list(&listed),
                listed,
                original: None,
            }
        })
    }

    fn unnamed(root: Option<&SchemaValueObject>) -> Self {
        Self {
            text: ANY_PARAMETERS.to_owned(),
            listed: Vec::new(),
            original: root.map(ToString::to_string),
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
    schema.member("properties").is_some() || is_object && !is_open(schema)
}

/// Whether the schema takes its members from other schemas.
fn is_open(schema: &SchemaValueObject) -> bool {
    COMBINATIONS
        .iter()
        .any(|other| schema.member(other).is_some())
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
    let parts: Vec<String> = named
        .into_iter()
        .map(named_text)
        .chain(mapped_text(&mapped))
        .collect();
    parts.join(", ")
}

fn named_text(parameter: &ParameterDescriptionValueObject) -> String {
    let default = if parameter.is_required { "" } else { " = ..." };
    format!("{}: {}{default}", parameter.name, parameter.type_text)
}

/// The parameters Python cannot name, as one map.
fn mapped_text(parameters: &[&ParameterDescriptionValueObject]) -> Option<String> {
    let members: Vec<_> = parameters
        .iter()
        .map(|parameter| format!("{}: {}", quoted(&parameter.name), parameter.type_text))
        .collect();
    (!members.is_empty()).then(|| format!("**{{{}}}", members.join(", ")))
}

fn example_of(type_text: &str) -> &str {
    EXAMPLES
        .iter()
        .find(|(name, _)| *name == type_text)
        .map_or("...", |(_, example)| example)
}

#[cfg(test)]
#[path = "function_description_value_object_test.rs"]
mod function_description_value_object_test;
