use super::{SchemaValueObject, schema_from};
use crate::core::mod_test::{list, object, text};

#[test]
fn keeps_every_kind_of_node_and_the_order_of_members() {
    let schema = schema_from(r#"{"z": [null, true, 1.50], "a": {"type": "string"}}"#);

    assert_eq!(
        schema,
        object(vec![
            (
                "z",
                list(vec![
                    SchemaValueObject::Null,
                    SchemaValueObject::Boolean(true),
                    SchemaValueObject::Number("1.5".to_owned()),
                ])
            ),
            ("a", object(vec![("type", text("string"))])),
        ])
    );
}

#[test]
fn a_text_that_is_no_json_stays_as_it_is() {
    assert_eq!(schema_from("{"), text("{"));
}
