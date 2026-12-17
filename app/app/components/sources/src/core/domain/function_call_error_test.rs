use super::{FunctionCallError, FunctionCallErrorKindEnum};

#[test]
fn the_text_names_the_function_and_the_problem() {
    let error = FunctionCallError {
        kind: FunctionCallErrorKindEnum::SourceError,
        function: "github.search_issues".to_owned(),
        message: "Validation Failed: query is empty".to_owned(),
    };

    assert_eq!(
        error.to_string(),
        "github.search_issues: Validation Failed: query is empty"
    );
}
