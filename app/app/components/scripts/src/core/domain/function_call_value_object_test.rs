use super::{CallError, CallErrorKindEnum};

#[test]
fn a_call_error_names_the_function() {
    let error = CallError {
        kind: CallErrorKindEnum::Refused,
        function: "github.search_issues".to_owned(),
        message: "query is empty".to_owned(),
    };
    assert_eq!(error.to_string(), "github.search_issues: query is empty");
    assert_eq!(error.kind.to_string(), "refused");
}
