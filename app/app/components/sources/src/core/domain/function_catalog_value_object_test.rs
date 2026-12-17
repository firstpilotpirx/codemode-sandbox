use super::{
    FunctionCatalogValueObject, FunctionIdValueObject, SourceNameValueObject, ToolValueObject,
};

fn catalog(tools: &[&str]) -> FunctionCatalogValueObject {
    let tools = tools
        .iter()
        .map(|name| ToolValueObject {
            name: (*name).to_owned(),
            description: String::new(),
            input_schema: None,
            output_schema: None,
        })
        .collect();
    let source = SourceNameValueObject::try_from("github".to_owned()).unwrap();
    FunctionCatalogValueObject::of_tools(&source, tools)
}

fn ids(catalog: &FunctionCatalogValueObject) -> Vec<String> {
    catalog
        .functions()
        .iter()
        .map(|function| function.id.to_string())
        .collect()
}

#[test]
fn the_second_of_two_equal_ids_gets_a_number() {
    let catalog = catalog(&["get-issue", "get.issue", "get issue"]);

    assert_eq!(
        ids(&catalog),
        [
            "github.get_issue",
            "github.get_issue_2",
            "github.get_issue_3"
        ]
    );
}

#[test]
fn a_number_never_meets_the_id_of_another_tool() {
    let catalog = catalog(&["a-b", "a_b_2", "a.b"]);

    assert_eq!(
        ids(&catalog),
        ["github.a_b", "github.a_b_2", "github.a_b_3"]
    );
}

#[test]
fn an_id_leads_to_the_name_the_source_uses() {
    let catalog = catalog(&["get-issue", "get.issue"]);
    let id = FunctionIdValueObject::from("github.get_issue_2".to_owned());

    let found = catalog
        .find(&id)
        .map(|function| function.tool.name.as_str());

    assert_eq!(found, Some("get.issue"));
}

#[test]
fn an_unknown_id_finds_nothing() {
    let id = FunctionIdValueObject::from("github.close_issue".to_owned());

    assert_eq!(catalog(&["get-issue"]).find(&id), None);
}
