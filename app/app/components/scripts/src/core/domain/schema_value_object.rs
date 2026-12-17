//! The small tree a source's JSON Schema is held in.

use std::fmt::{self, Display, Formatter};

/// One node of a schema, as the source wrote it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SchemaValueObject {
    Null,
    Boolean(bool),
    /// The number's own text, so no digit is lost.
    Number(String),
    Text(String),
    List(Vec<Self>),
    /// The members in the source's order.
    Object(Vec<(String, Self)>),
}

impl SchemaValueObject {
    #[must_use]
    pub fn member(&self, name: &str) -> Option<&Self> {
        self.members()
            .iter()
            .find_map(|(own, value)| (own == name).then_some(value))
    }

    #[must_use]
    pub fn members(&self) -> &[(String, Self)] {
        if let Self::Object(members) = self {
            members
        } else {
            &[]
        }
    }

    #[must_use]
    pub fn items(&self) -> &[Self] {
        if let Self::List(items) = self {
            items
        } else {
            &[]
        }
    }

    #[must_use]
    pub fn text(&self) -> Option<&str> {
        if let Self::Text(text) = self {
            Some(text)
        } else {
            None
        }
    }

    /// The node a local reference such as `#/$defs/Issue` points to, seen from this root.
    #[must_use]
    pub fn at(&self, reference: &str) -> Option<&Self> {
        reference
            .strip_prefix('#')?
            .split('/')
            .skip(1)
            .map(|step| step.replace("~1", "/").replace("~0", "~"))
            .try_fold(self, |node, step| {
                node.member(&step)
                    .or_else(|| node.items().get(step.parse::<usize>().ok()?))
            })
    }
}

/// The node as JSON text.
impl Display for SchemaValueObject {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        match self {
            Self::Null => formatter.write_str("null"),
            Self::Boolean(value) => write!(formatter, "{value}"),
            Self::Number(digits) => formatter.write_str(digits),
            Self::Text(text) => formatter.write_str(&quoted(text)),
            Self::List(items) => {
                let items: Vec<_> = items.iter().map(ToString::to_string).collect();
                write!(formatter, "[{}]", items.join(", "))
            }
            Self::Object(members) => {
                let members: Vec<_> = members
                    .iter()
                    .map(|(name, value)| format!("{}: {value}", quoted(name)))
                    .collect();
                write!(formatter, "{{{}}}", members.join(", "))
            }
        }
    }
}

/// The text in double quotes, as both JSON and Python write it.
pub(crate) fn quoted(text: &str) -> String {
    let escaped: String = text
        .chars()
        .map(|character| match character {
            '"' | '\\' => format!("\\{character}"),
            '\n' => "\\n".to_owned(),
            '\t' => "\\t".to_owned(),
            control if control.is_control() => format!("\\u{:04x}", u32::from(control)),
            other => other.to_string(),
        })
        .collect();
    format!("\"{escaped}\"")
}

#[cfg(test)]
#[path = "schema_value_object_test.rs"]
mod schema_value_object_test;
