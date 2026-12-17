use super::{FunctionCatalogValueObject, UnavailableSourceValueObject};

#[test]
fn a_catalog_without_any_source_says_so() {
    assert!(FunctionCatalogValueObject::default().has_no_sources());
}

#[test]
fn a_source_counts_whether_it_answered_or_not() {
    let connected = FunctionCatalogValueObject {
        connected: vec!["github".to_owned()],
        ..Default::default()
    };
    let unavailable = FunctionCatalogValueObject {
        unavailable: vec![UnavailableSourceValueObject {
            name: "jira".to_owned(),
            reason: "command not found: jira-mcp".to_owned(),
        }],
        ..Default::default()
    };
    assert!(!connected.has_no_sources());
    assert!(!unavailable.has_no_sources());
}
