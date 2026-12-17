use super::{
    FunctionListResponse, FunctionResponse, JsonTextValueObject, SourceFunctionsValueObject,
    SourceNameValueObject, UnavailableSourceResponse,
};
use crate::core::domain::{
    function_catalog_value_object::FunctionCatalogValueObject,
    source_unavailable_error::SourceUnavailableError, tool_value_object::ToolValueObject,
};

fn name(text: &str) -> SourceNameValueObject {
    SourceNameValueObject::try_from(text.to_owned()).unwrap()
}

#[test]
fn a_missing_source_stands_apart_from_the_functions_of_the_others() {
    let tool = ToolValueObject {
        name: "get-issue".to_owned(),
        description: "Get one issue".to_owned(),
        input_schema: Some(JsonTextValueObject::from_checked("{}".to_owned())),
        output_schema: None,
    };
    let catalog = FunctionCatalogValueObject::of_tools(&name("github"), vec![tool]);
    let sources = vec![
        SourceFunctionsValueObject {
            source: name("jira"),
            functions: Err(SourceUnavailableError(
                "command not found: jira-mcp".to_owned(),
            )),
        },
        SourceFunctionsValueObject {
            source: name("github"),
            functions: Ok(catalog.functions().to_vec()),
        },
    ];

    let list = FunctionListResponse::from_sources(sources);

    assert_eq!(list.connected, ["github"]);
    assert_eq!(
        list.unavailable,
        [UnavailableSourceResponse {
            source: "jira".to_owned(),
            reason: "command not found: jira-mcp".to_owned(),
        }]
    );
    assert_eq!(
        list.functions,
        [FunctionResponse {
            source: "github".to_owned(),
            id: "github.get_issue".to_owned(),
            description: "Get one issue".to_owned(),
            input_schema: Some("{}".to_owned()),
            output_schema: None,
        }]
    );
}
