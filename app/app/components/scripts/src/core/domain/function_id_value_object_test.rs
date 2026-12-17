use super::{FunctionIdValueObject, is_python_name};

#[test]
fn an_id_holds_the_source_and_the_function() {
    let id = FunctionIdValueObject::new("github", "search_issues");
    assert_eq!(id.as_str(), "github.search_issues");
    assert_eq!((id.source(), id.function()), ("github", "search_issues"));
}

#[test]
fn a_script_reaches_a_function_by_its_names() {
    let id = FunctionIdValueObject::new("github", "search_issues");
    assert_eq!(id.python_path(), "sdk.github.search_issues");
}

#[test]
fn a_name_python_cannot_write_is_reached_by_getattr() {
    let id = FunctionIdValueObject::new("my-docs", "import");
    assert_eq!(
        id.python_path(),
        r#"getattr(getattr(sdk, "my-docs"), "import")"#
    );
}

#[test]
fn python_names_start_with_a_letter_and_are_no_keyword() {
    assert!(is_python_name("_per_page2"));
    for name in ["", "page-size", "2fa", "from", "None"] {
        assert!(!is_python_name(name), "{name}");
    }
}
