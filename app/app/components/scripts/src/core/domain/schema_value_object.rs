//! The small tree a source's JSON Schema is held in.

use std::fmt::{self, Display, Formatter};

const JSON_WORDS: [(SchemaValueObject, &str); 3] = [
    (SchemaValueObject::Null, "null"),
    (SchemaValueObject::Boolean(true), "true"),
    (SchemaValueObject::Boolean(false), "false"),
];

/// The characters with a short escape of their own.
const ESCAPES: [(char, &str); 4] = [('"', "\\\""), ('\\', "\\\\"), ('\n', "\\n"), ('\t', "\\t")];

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
            .map(unescaped)
            .try_fold(self, |node, step| node.child(&step))
    }

    /// The member of this name, or the item at this place.
    fn child(&self, step: &str) -> Option<&Self> {
        self.member(step)
            .or_else(|| self.items().get(step.parse::<usize>().ok()?))
    }

    #[must_use]
    pub(crate) const fn is_object(&self) -> bool {
        matches!(self, Self::Object(_))
    }

    /// Whether the node holds other nodes.
    #[must_use]
    pub(crate) const fn is_nested(&self) -> bool {
        matches!(self, Self::List(_) | Self::Object(_))
    }

    /// The word a language has for `null`, `true` and `false`.
    #[must_use]
    pub(crate) fn word_in(&self, words: &[(Self, &'static str)]) -> Option<&'static str> {
        words
            .iter()
            .find_map(|(node, word)| (node == self).then_some(*word))
    }

    /// The JSON text of a node that holds no other.
    fn plain_text(&self) -> String {
        if let Self::Number(digits) = self {
            return digits.clone();
        }
        self.text().map_or_else(
            || self.word_in(&JSON_WORDS).unwrap_or_default().to_owned(),
            quoted,
        )
    }
}

/// The node as JSON text.
impl Display for SchemaValueObject {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        if let Self::List(items) = self {
            return write!(formatter, "[{}]", joined(items.iter().map(Self::to_string)));
        }
        if let Self::Object(members) = self {
            return write!(formatter, "{{{}}}", joined(members.iter().map(member_text)));
        }
        formatter.write_str(&self.plain_text())
    }
}

fn joined(texts: impl Iterator<Item = String>) -> String {
    texts.collect::<Vec<_>>().join(", ")
}

fn member_text((name, value): &(String, SchemaValueObject)) -> String {
    format!("{}: {value}", quoted(name))
}

/// One step of a reference without its escapes.
fn unescaped(step: &str) -> String {
    step.replace("~1", "/").replace("~0", "~")
}

/// The text in double quotes, as both JSON and Python write it.
pub(crate) fn quoted(text: &str) -> String {
    let escaped: String = text.chars().map(escaped).collect();
    format!("\"{escaped}\"")
}

fn escaped(character: char) -> String {
    let listed = ESCAPES.iter().find(|(own, _)| *own == character);
    if let Some((_, escape)) = listed {
        return (*escape).to_owned();
    }
    unlisted(character)
}

fn unlisted(character: char) -> String {
    if character.is_control() {
        format!("\\u{:04x}", u32::from(character))
    } else {
        character.to_string()
    }
}

#[cfg(test)]
#[path = "schema_value_object_test.rs"]
mod schema_value_object_test;
