use super::{FunctionIdValueObject, FunctionValueObject, ToolValueObject};

#[test]
fn the_function_keeps_the_name_the_source_uses() {
    let function = FunctionValueObject {
        id: FunctionIdValueObject::from("github.get_issue".to_owned()),
        tool: ToolValueObject {
            name: "get-issue".to_owned(),
            description: String::new(),
            input_schema: None,
            output_schema: None,
        },
    };

    assert_eq!(function.id.to_string(), "github.get_issue");
    assert_eq!(function.tool.name, "get-issue");
}
