//! A schema as a Python type.

use crate::core::domain::schema_value_object::SchemaValueObject;

const ANY: &str = "Any";

/// What a schema says for people only; it does not change the type.
const REMARKS: [&str; 6] = [
    "description",
    "title",
    "default",
    "examples",
    "$schema",
    "$comment",
];

/// The Python names of the types that hold nothing else.
const PLAIN_TYPES: [(&str, &str); 5] = [
    ("string", "str"),
    ("integer", "int"),
    ("number", "float"),
    ("boolean", "bool"),
    ("null", "None"),
];

const PYTHON_WORDS: [(SchemaValueObject, &str); 3] = [
    (SchemaValueObject::Null, "None"),
    (SchemaValueObject::Boolean(true), "True"),
    (SchemaValueObject::Boolean(false), "False"),
];

/// How many references may lead to one another before the type is any value.
const MAX_OPEN_REFERENCES: usize = 8;

/// The Python type of a value, and the source's own text where Python cannot say it all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PythonTypeValueObject {
    pub text: String,
    pub original: Option<String>,
}

impl PythonTypeValueObject {
    /// Reads `schema`, whose local references are seen from `root`.
    #[must_use]
    pub fn from_schema(schema: &SchemaValueObject, root: &SchemaValueObject) -> Self {
        Reader {
            root,
            open: Vec::new(),
        }
        .read(schema)
    }

    /// Reads a schema that is its own root.
    pub(crate) fn from_root(root: &SchemaValueObject) -> Self {
        Self::from_schema(root, root)
    }

    /// The type of a value nothing is known about.
    pub(crate) fn any() -> Self {
        Self::plain(ANY)
    }

    /// Whether the text says all the source says.
    const fn is_whole(&self) -> bool {
        self.original.is_none()
    }

    fn plain(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            original: None,
        }
    }

    fn with_original(text: impl Into<String>, schema: &SchemaValueObject) -> Self {
        Self {
            text: text.into(),
            original: Some(schema.to_string()),
        }
    }
}

/// Reads one schema; `open` holds the references it is inside of.
struct Reader<'a> {
    root: &'a SchemaValueObject,
    open: Vec<&'a str>,
}

impl<'a> Reader<'a> {
    fn read(&mut self, schema: &'a SchemaValueObject) -> PythonTypeValueObject {
        if let Some(reference) = schema.member("$ref") {
            return self.follow(schema, reference.text().unwrap_or_default());
        }
        constants(schema).unwrap_or_else(|| self.read_combined(schema))
    }

    fn read_combined(&mut self, schema: &'a SchemaValueObject) -> PythonTypeValueObject {
        if let Some(choices) = choices_of(schema) {
            return self.any_of(schema, choices);
        }
        if let Some([only]) = schema.member("allOf").map(SchemaValueObject::items) {
            return self.read(only);
        }
        self.read_named(schema)
    }

    fn any_of(
        &mut self,
        schema: &SchemaValueObject,
        choices: &'a [SchemaValueObject],
    ) -> PythonTypeValueObject {
        let types: Vec<_> = choices.iter().map(|choice| self.read(choice)).collect();
        union(schema, &types)
    }

    fn read_named(&mut self, schema: &'a SchemaValueObject) -> PythonTypeValueObject {
        let Some(named) = schema.member("type") else {
            return self.read_unnamed(schema);
        };
        if let Some(name) = named.text() {
            return self.of_type(name, schema);
        }
        self.any_type_of(named.items(), schema)
    }

    fn read_unnamed(&mut self, schema: &'a SchemaValueObject) -> PythonTypeValueObject {
        if schema.member("properties").is_some() {
            self.object(schema)
        } else {
            any_value(schema)
        }
    }

    fn any_type_of(
        &mut self,
        names: &[SchemaValueObject],
        schema: &'a SchemaValueObject,
    ) -> PythonTypeValueObject {
        let types: Vec<_> = names
            .iter()
            .map(|name| self.of_type(name.text().unwrap_or_default(), schema))
            .collect();
        union(schema, &types)
    }

    fn of_type(&mut self, name: &str, schema: &'a SchemaValueObject) -> PythonTypeValueObject {
        plain_type(name).unwrap_or_else(|| self.container(name, schema))
    }

    fn container(&mut self, name: &str, schema: &'a SchemaValueObject) -> PythonTypeValueObject {
        if name == "array" {
            return self.holding(schema, schema.member("items"), "list[");
        }
        if name == "object" {
            return self.object(schema);
        }
        PythonTypeValueObject::with_original(ANY, schema)
    }

    fn object(&mut self, schema: &'a SchemaValueObject) -> PythonTypeValueObject {
        let has_names = schema
            .member("properties")
            .is_some_and(|properties| !properties.members().is_empty());
        if has_names {
            return PythonTypeValueObject::with_original("dict[str, Any]", schema);
        }
        self.holding(schema, schema.member("additionalProperties"), "dict[str, ")
    }

    /// A list or a map, whose type is `opening`, the type of what it holds and `]`.
    fn holding(
        &mut self,
        schema: &SchemaValueObject,
        held: Option<&'a SchemaValueObject>,
        opening: &str,
    ) -> PythonTypeValueObject {
        let Some(inner) = self.read_held(held) else {
            return PythonTypeValueObject::plain(format!("{opening}{ANY}]"));
        };
        PythonTypeValueObject {
            text: format!("{opening}{}]", inner.text),
            original: inner.original.map(|_| schema.to_string()),
        }
    }

    fn read_held(&mut self, held: Option<&'a SchemaValueObject>) -> Option<PythonTypeValueObject> {
        held.filter(|held| held.is_object())
            .map(|held| self.read(held))
    }

    fn follow(&mut self, schema: &SchemaValueObject, reference: &'a str) -> PythonTypeValueObject {
        let is_too_deep = self.open.len() == MAX_OPEN_REFERENCES;
        let target = self.root.at(reference);
        let Some(target) = target.filter(|_| !is_too_deep && !self.open.contains(&reference))
        else {
            return PythonTypeValueObject::with_original(ANY, schema);
        };
        self.open.push(reference);
        let python = self.read(target);
        self.open.pop();
        python
    }
}

fn plain_type(name: &str) -> Option<PythonTypeValueObject> {
    PLAIN_TYPES
        .iter()
        .find(|(own, _)| *own == name)
        .map(|(_, python)| PythonTypeValueObject::plain(*python))
}

/// The schemas of which a value fits one.
fn choices_of(schema: &SchemaValueObject) -> Option<&[SchemaValueObject]> {
    ["anyOf", "oneOf"]
        .into_iter()
        .find_map(|name| schema.member(name))
        .map(SchemaValueObject::items)
}

fn any_value(schema: &SchemaValueObject) -> PythonTypeValueObject {
    if says_nothing(schema) {
        PythonTypeValueObject::any()
    } else {
        PythonTypeValueObject::with_original(ANY, schema)
    }
}

fn says_nothing(schema: &SchemaValueObject) -> bool {
    *schema == SchemaValueObject::Boolean(true) || schema.is_object() && has_only_remarks(schema)
}

fn has_only_remarks(schema: &SchemaValueObject) -> bool {
    schema
        .members()
        .iter()
        .all(|(name, _)| REMARKS.contains(&name.as_str()))
}

/// The type of a value that is one of some listed ones.
fn constants(schema: &SchemaValueObject) -> Option<PythonTypeValueObject> {
    let one = schema.member("const").map(std::slice::from_ref);
    let listed = schema.member("enum").map(SchemaValueObject::items);
    listed.or(one).map(|values| literal(schema, values))
}

fn literal(schema: &SchemaValueObject, values: &[SchemaValueObject]) -> PythonTypeValueObject {
    let values: Option<Vec<String>> = values.iter().map(python_constant).collect();
    let Some(values) = values.filter(|values| !values.is_empty()) else {
        return PythonTypeValueObject::with_original(ANY, schema);
    };
    PythonTypeValueObject::plain(format!("Literal[{}]", values.join(", ")))
}

/// The value as Python writes it: `None`, `True` and `False` differ from JSON.
fn python_constant(value: &SchemaValueObject) -> Option<String> {
    (!value.is_nested()).then(|| {
        value
            .word_in(&PYTHON_WORDS)
            .map_or_else(|| value.to_string(), str::to_owned)
    })
}

fn union(schema: &SchemaValueObject, types: &[PythonTypeValueObject]) -> PythonTypeValueObject {
    let is_whole = types.iter().all(PythonTypeValueObject::is_whole);
    let text = union_text(types);
    if is_whole && !types.is_empty() {
        PythonTypeValueObject::plain(text)
    } else {
        PythonTypeValueObject::with_original(text, schema)
    }
}

fn union_text(types: &[PythonTypeValueObject]) -> String {
    let names = distinct_names(types);
    if names.is_empty() || names.contains(&ANY) {
        ANY.to_owned()
    } else {
        names.join(" | ")
    }
}

fn distinct_names(types: &[PythonTypeValueObject]) -> Vec<&str> {
    let mut names = Vec::new();
    for python in types {
        if !names.contains(&python.text.as_str()) {
            names.push(python.text.as_str());
        }
    }
    names
}

#[cfg(test)]
#[path = "python_type_value_object_test.rs"]
mod python_type_value_object_test;
