use super::{SchemaValueObject as Schema, quoted};
use crate::core::mod_test::{list, object, text};

#[test]
fn a_reference_is_followed_by_its_path() {
    let root = object(vec![(
        "$defs",
        object(vec![("a/b~c", list(vec![Schema::Null, text("found")]))]),
    )]);

    assert_eq!(root.at("#/$defs/a~1b~0c/1"), Some(&text("found")));
    assert_eq!(root.at("#"), Some(&root));
    assert_eq!(root.at("#/$defs/missing"), None);
    assert_eq!(root.at("other.json#/$defs"), None);
}

#[test]
fn a_node_prints_as_json() {
    let node = object(vec![
        ("enum", list(vec![text("a\"b\n"), Schema::Null])),
        ("minimum", Schema::Number("1.50".to_owned())),
        ("open", Schema::Boolean(true)),
    ]);

    assert_eq!(
        node.to_string(),
        r#"{"enum": ["a\"b\n", null], "minimum": 1.50, "open": true}"#
    );
}

#[test]
fn a_control_character_is_escaped() {
    assert_eq!(quoted("\u{1}\\"), "\"\\u0001\\\\\"");
}

#[test]
fn asking_a_node_for_what_it_is_not_gives_nothing() {
    assert_eq!(text("x").member("type"), None);
    assert_eq!(text("x").members(), []);
    assert_eq!(text("x").items(), []);
    assert_eq!(Schema::Null.text(), None);
}
