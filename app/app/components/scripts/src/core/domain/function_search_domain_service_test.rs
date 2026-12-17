use super::{FunctionSearchDomainService, MAX_MATCHES};
use crate::core::domain::function_value_object::FunctionValueObject;
use crate::core::mod_test::function;

fn found<'a>(functions: &'a [FunctionValueObject], query: &str) -> Vec<&'a str> {
    FunctionSearchDomainService::search(functions, query)
        .iter()
        .map(|function| function.id.function())
        .collect()
}

#[test]
fn every_word_counts_in_any_order() {
    let functions = [
        function("list_commits", "List commits"),
        function("list_issues", "List issues of one repository"),
        function("search_code", "Search code"),
        function("search_issues", "Search issues in repositories"),
    ];
    assert_eq!(found(&functions, "issue search")[0], "search_issues");
}

#[test]
fn names_split_at_marks_and_capitals() {
    let functions = [
        function("getPullRequest", ""),
        function("merge-pull", ""),
        function("readHTTPLog", ""),
    ];
    assert_eq!(found(&functions, "request"), ["getPullRequest"]);
    assert_eq!(found(&functions, "MERGE"), ["merge-pull"]);
    assert_eq!(found(&functions, "http log"), ["readHTTPLog"]);
}

#[test]
fn a_word_in_the_name_counts_more_than_in_the_description() {
    let functions = [
        function("a_tool", "Works with a release"),
        function("get_release", "Reads it"),
    ];
    assert_eq!(found(&functions, "release"), ["get_release", "a_tool"]);
}

#[test]
fn equal_matches_are_in_alphabetical_order() {
    let functions = [
        function("issue_b", ""),
        function("issue_c", ""),
        function("issue_a", ""),
    ];
    assert_eq!(
        found(&functions, "issue"),
        ["issue_a", "issue_b", "issue_c"]
    );
}

#[test]
fn at_most_twenty_are_found() {
    let functions: Vec<_> = (0..30)
        .map(|number| function(&format!("issue_{number}"), ""))
        .collect();
    assert_eq!(found(&functions, "issue").len(), MAX_MATCHES);
}

#[test]
fn words_that_match_nothing_find_nothing() {
    let functions = [function("list_issues", "List issues")];
    assert_eq!(found(&functions, "weather"), Vec::<&str>::new());
    assert_eq!(found(&functions, " "), Vec::<&str>::new());
}
