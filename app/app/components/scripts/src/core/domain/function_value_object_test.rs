use crate::core::mod_test::function;

#[test]
fn the_summary_is_the_first_line_that_says_something() {
    let function = function("get_issue", "\n  Get one issue  \nWith its text");
    assert_eq!(function.summary(), "Get one issue");
}

#[test]
fn a_function_without_a_description_has_an_empty_summary() {
    assert_eq!(function("get_issue", "").summary(), "");
}
