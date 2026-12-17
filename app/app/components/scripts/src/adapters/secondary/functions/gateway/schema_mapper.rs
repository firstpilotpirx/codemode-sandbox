//! Turns a JSON Schema text into the component's own tree.

use serde_json::{Value, from_str};

use crate::core::domain::schema_value_object::SchemaValueObject;

type NodeReader = fn(&Value) -> Option<SchemaValueObject>;

const NODE_READERS: [NodeReader; 5] = [boolean, number, text, list, object];

/// The tree of a JSON text. A text the program cannot read stays as it is, so the function is
/// still described.
pub(super) fn schema_from(json: &str) -> SchemaValueObject {
    from_str(json).map_or_else(
        |_| SchemaValueObject::Text(json.to_owned()),
        |value| node(&value),
    )
}

fn node(value: &Value) -> SchemaValueObject {
    NODE_READERS
        .iter()
        .find_map(|read| read(value))
        .unwrap_or(SchemaValueObject::Null)
}

fn boolean(value: &Value) -> Option<SchemaValueObject> {
    value.as_bool().map(SchemaValueObject::Boolean)
}

fn number(value: &Value) -> Option<SchemaValueObject> {
    value
        .as_number()
        .map(ToString::to_string)
        .map(SchemaValueObject::Number)
}

fn text(value: &Value) -> Option<SchemaValueObject> {
    value
        .as_str()
        .map(str::to_owned)
        .map(SchemaValueObject::Text)
}

fn list(value: &Value) -> Option<SchemaValueObject> {
    let items = value.as_array()?;
    Some(SchemaValueObject::List(items.iter().map(node).collect()))
}

fn object(value: &Value) -> Option<SchemaValueObject> {
    let members = value.as_object()?.iter();
    let members = members.map(|(name, value)| (name.clone(), node(value)));
    Some(SchemaValueObject::Object(members.collect()))
}

#[cfg(test)]
#[path = "schema_mapper_test.rs"]
mod schema_mapper_test;
