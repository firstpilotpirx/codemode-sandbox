//! A schema as a Python type.

use crate::core::domain::schema_value_object::{SchemaValueObject, quoted};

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
        if let Some(values) = schema.member("enum") {
            return literal(schema, values.items());
        }
        if let Some(value) = schema.member("const") {
            return literal(schema, std::slice::from_ref(value));
        }
        if let Some(choices) = schema.member("anyOf").or_else(|| schema.member("oneOf")) {
            let types = choices.items().iter().map(|choice| self.read(choice));
            return union(schema, types.collect());
        }
        if let Some([only]) = schema.member("allOf").map(SchemaValueObject::items) {
            return self.read(only);
        }
        self.read_named(schema)
    }

    fn read_named(&mut self, schema: &'a SchemaValueObject) -> PythonTypeValueObject {
        let Some(named) = schema.member("type") else {
            return if schema.member("properties").is_some() {
                self.object(schema)
            } else {
                any_value(schema)
            };
        };
        if let Some(name) = named.text() {
            return self.of_type(name, schema);
        }
        let types = named
            .items()
            .iter()
            .map(|name| self.of_type(name.text().unwrap_or_default(), schema));
        union(schema, types.collect())
    }

    fn of_type(&mut self, name: &str, schema: &'a SchemaValueObject) -> PythonTypeValueObject {
        match name {
            "string" => PythonTypeValueObject::plain("str"),
            "integer" => PythonTypeValueObject::plain("int"),
            "number" => PythonTypeValueObject::plain("float"),
            "boolean" => PythonTypeValueObject::plain("bool"),
            "null" => PythonTypeValueObject::plain("None"),
            "array" => self.holding(schema, schema.member("items"), "list["),
            "object" => self.object(schema),
            _ => PythonTypeValueObject::with_original(ANY, schema),
        }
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
        let held = held.filter(|held| matches!(held, SchemaValueObject::Object(_)));
        let Some(inner) = held.map(|held| self.read(held)) else {
            return PythonTypeValueObject::plain(format!("{opening}{ANY}]"));
        };
        PythonTypeValueObject {
            text: format!("{opening}{}]", inner.text),
            original: inner.original.map(|_| schema.to_string()),
        }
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

fn any_value(schema: &SchemaValueObject) -> PythonTypeValueObject {
    let says_nothing = *schema == SchemaValueObject::Boolean(true)
        || matches!(schema, SchemaValueObject::Object(_))
            && schema
                .members()
                .iter()
                .all(|(name, _)| REMARKS.contains(&name.as_str()));
    if says_nothing {
        PythonTypeValueObject::plain(ANY)
    } else {
        PythonTypeValueObject::with_original(ANY, schema)
    }
}

fn literal(schema: &SchemaValueObject, values: &[SchemaValueObject]) -> PythonTypeValueObject {
    let values: Option<Vec<String>> = values.iter().map(python_constant).collect();
    match values {
        Some(values) if !values.is_empty() => {
            PythonTypeValueObject::plain(format!("Literal[{}]", values.join(", ")))
        }
        Some(_) | None => PythonTypeValueObject::with_original(ANY, schema),
    }
}

fn python_constant(value: &SchemaValueObject) -> Option<String> {
    match value {
        SchemaValueObject::Null => Some("None".to_owned()),
        SchemaValueObject::Boolean(true) => Some("True".to_owned()),
        SchemaValueObject::Boolean(false) => Some("False".to_owned()),
        SchemaValueObject::Number(digits) => Some(digits.clone()),
        SchemaValueObject::Text(text) => Some(quoted(text)),
        SchemaValueObject::List(_) | SchemaValueObject::Object(_) => None,
    }
}

fn union(schema: &SchemaValueObject, types: Vec<PythonTypeValueObject>) -> PythonTypeValueObject {
    let is_whole = types.iter().all(|python| python.original.is_none());
    let mut names: Vec<String> = Vec::new();
    for python in types {
        if !names.contains(&python.text) {
            names.push(python.text);
        }
    }
    let takes_anything = names.is_empty() || names.iter().any(|name| name == ANY);
    let text = if takes_anything {
        ANY.to_owned()
    } else {
        names.join(" | ")
    };
    if is_whole && !names.is_empty() {
        PythonTypeValueObject::plain(text)
    } else {
        PythonTypeValueObject::with_original(text, schema)
    }
}

#[cfg(test)]
#[path = "python_type_value_object_test.rs"]
mod python_type_value_object_test;
