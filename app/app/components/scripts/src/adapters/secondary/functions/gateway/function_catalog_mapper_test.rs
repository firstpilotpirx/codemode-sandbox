use super::{FunctionListResponse, FunctionResponse, UnavailableSourceResponse, catalog_from};
use crate::core::mod_test::{object, of_type, text, two_sources};

#[test]
fn keeps_names_texts_schemas_and_missing_sources() {
    let list = FunctionListResponse {
        functions: vec![FunctionResponse {
            source: "github".to_owned(),
            id: "github.search_issues".to_owned(),
            description: "Search issues".to_owned(),
            input_schema: Some(r#"{"type":"object"}"#.to_owned()),
            output_schema: None,
        }],
        connected: vec!["github".to_owned()],
        unavailable: vec![UnavailableSourceResponse {
            source: "jira".to_owned(),
            reason: "command not found: jira-mcp".to_owned(),
        }],
    };

    let catalog = catalog_from(list);

    let function = &catalog.functions[0];
    assert_eq!(function.id.as_str(), "github.search_issues");
    assert_eq!(function.description, "Search issues");
    assert_eq!(
        function.parameters,
        Some(object(vec![("type", text("object"))]))
    );
    assert_eq!(function.parameters, Some(of_type("object")));
    assert_eq!(function.answer, None);
    assert_eq!(catalog.connected, ["github"]);
    assert_eq!(catalog.unavailable, two_sources().unavailable);
}
