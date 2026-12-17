use super::{ClosestNamesDomainService, MAX_CLOSEST};
use crate::core::domain::function_id_value_object::FunctionIdValueObject;

fn closest(functions: &[&str], wanted: &str) -> Vec<String> {
    let known: Vec<_> = functions
        .iter()
        .map(|name| FunctionIdValueObject::new("github", name))
        .collect();
    ClosestNamesDomainService::closest(&known, wanted)
        .iter()
        .map(|id| id.as_str().to_owned())
        .collect()
}

#[test]
fn a_misspelled_name_finds_the_right_one_first() {
    let functions = ["get_issue", "search_code", "search_issues"];
    assert_eq!(
        closest(&functions, "github.search_izzuez")[0],
        "github.search_issues"
    );
}

#[test]
fn a_name_without_its_source_is_found() {
    assert_eq!(
        closest(&["search_issues"], "Search_Issues"),
        ["github.search_issues"]
    );
}

#[test]
fn only_the_closest_few_are_offered() {
    let functions = ["issue_a", "issue_b", "issue_c", "issue_d"];
    assert_eq!(closest(&functions, "github.issue_x").len(), MAX_CLOSEST);
}

#[test]
fn a_name_like_no_other_gets_no_offer() {
    assert_eq!(closest(&["search_issues"], "weather"), Vec::<String>::new());
}
