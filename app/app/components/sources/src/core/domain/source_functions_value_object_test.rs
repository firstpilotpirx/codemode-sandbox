use super::{SourceFunctionsValueObject, SourceNameValueObject, SourceUnavailableError};

#[test]
fn a_source_without_functions_is_not_a_missing_source() {
    let source = SourceNameValueObject::try_from("jira".to_owned()).unwrap();
    let empty = SourceFunctionsValueObject {
        source: source.clone(),
        functions: Ok(Vec::new()),
    };
    let missing = SourceFunctionsValueObject {
        source,
        functions: Err(SourceUnavailableError("it did not start".to_owned())),
    };

    assert_ne!(empty, missing);
}
