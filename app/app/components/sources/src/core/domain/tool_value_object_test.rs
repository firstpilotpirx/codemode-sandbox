use super::{JsonTextValueObject, ToolValueObject};

#[test]
fn a_tool_with_another_schema_is_another_tool() {
    let without = ToolValueObject {
        name: "get-issue".to_owned(),
        description: String::new(),
        input_schema: None,
        output_schema: None,
    };
    let with = ToolValueObject {
        input_schema: Some(JsonTextValueObject::from_checked("{}".to_owned())),
        ..without.clone()
    };

    assert_ne!(without, with);
}
