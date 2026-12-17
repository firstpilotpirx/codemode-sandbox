use super::PythonTypeValueObject;
use crate::core::domain::schema_value_object::SchemaValueObject as Schema;
use crate::core::mod_test::{list, object, of_type, text};

fn read(schema: &Schema) -> PythonTypeValueObject {
    PythonTypeValueObject::from_schema(schema, schema)
}

fn read_in(schema: &Schema, definitions: Vec<(&str, Schema)>) -> PythonTypeValueObject {
    PythonTypeValueObject::from_schema(schema, &object(vec![("$defs", object(definitions))]))
}

fn reference(path: &str) -> Schema {
    object(vec![("$ref", text(path))])
}

#[test]
fn the_plain_types_have_their_python_names() {
    let names = ["string", "integer", "number", "boolean", "null"];
    let types = names.map(|name| read(&of_type(name)).text);
    assert_eq!(types, ["str", "int", "float", "bool", "None"]);
}

#[test]
fn lists_and_maps_name_what_they_hold() {
    let numbers = object(vec![("type", text("array")), ("items", of_type("integer"))]);
    let map = object(vec![
        ("type", text("object")),
        ("additionalProperties", of_type("string")),
    ]);

    assert_eq!(read(&numbers).text, "list[int]");
    assert_eq!(read(&of_type("array")).text, "list[Any]");
    assert_eq!(read(&map).text, "dict[str, str]");
    assert_eq!(read(&of_type("object")).text, "dict[str, Any]");
}

#[test]
fn an_object_with_named_members_keeps_the_sources_text() {
    let schema = object(vec![(
        "properties",
        object(vec![("id", of_type("integer"))]),
    )]);
    let python = read(&schema);

    assert_eq!(python.text, "dict[str, Any]");
    assert_eq!(python.original, Some(schema.to_string()));
}

#[test]
fn an_enum_is_a_literal() {
    let values = vec![
        text("asc"),
        Schema::Number("5".to_owned()),
        Schema::Boolean(true),
        Schema::Null,
    ];
    let python = read(&object(vec![("enum", list(values))]));

    assert_eq!(python.text, r#"Literal["asc", 5, True, None]"#);
    assert_eq!(python.original, None);
    assert_eq!(
        read(&object(vec![("const", text("only"))])).text,
        r#"Literal["only"]"#
    );
}

#[test]
fn any_of_and_a_list_of_types_are_a_union_without_repeats() {
    let choices = vec![of_type("string"), of_type("null"), of_type("string")];

    assert_eq!(
        read(&object(vec![("anyOf", list(choices))])).text,
        "str | None"
    );
    let types = list(vec![text("integer"), text("null")]);
    assert_eq!(read(&object(vec![("type", types)])).text, "int | None");
}

#[test]
fn a_reference_by_path_is_followed() {
    let python = read_in(
        &reference("#/$defs/Order"),
        vec![("Order", of_type("string"))],
    );
    assert_eq!(python.text, "str");
    assert_eq!(python.original, None);
}

#[test]
fn a_reference_to_itself_ends_as_any_value_with_the_original() {
    let tree = object(vec![
        ("type", text("array")),
        ("items", reference("#/$defs/Tree")),
    ]);
    let original = tree.to_string();
    let python = read_in(&reference("#/$defs/Tree"), vec![("Tree", tree)]);

    assert_eq!(python.text, "list[Any]");
    assert_eq!(python.original, Some(original));
}

#[test]
fn a_reference_that_leads_nowhere_is_any_value_with_the_original() {
    let python = read_in(&reference("other.json"), Vec::new());
    assert_eq!(python.text, "Any");
    assert_eq!(
        python.original,
        Some(r#"{"$ref": "other.json"}"#.to_owned())
    );
}

#[test]
fn references_that_multiply_stay_short() {
    let doubled = |next: &str| {
        let path = format!("#/$defs/{next}");
        object(vec![(
            "anyOf",
            list(vec![reference(&path), reference(&path)]),
        )])
    };
    let names: Vec<String> = (0..60).map(|number| format!("n{number}")).collect();
    let definitions = names
        .iter()
        .zip(names.iter().skip(1))
        .map(|(name, next)| (name.as_str(), doubled(next)))
        .collect();

    assert_eq!(read_in(&reference("#/$defs/n0"), definitions).text, "Any");
}

#[test]
fn a_schema_that_says_nothing_is_any_value_without_an_original() {
    let described = object(vec![("description", text("Whatever"))]);
    for schema in [object(Vec::new()), Schema::Boolean(true), described] {
        let python = read(&schema);
        assert_eq!((python.text.as_str(), python.original), ("Any", None));
    }
}

#[test]
fn what_python_cannot_say_is_any_value_with_the_original() {
    let schema = object(vec![(
        "allOf",
        list(vec![of_type("string"), of_type("integer")]),
    )]);
    let python = read(&schema);
    assert_eq!(python.text, "Any");
    assert_eq!(python.original, Some(schema.to_string()));
}
