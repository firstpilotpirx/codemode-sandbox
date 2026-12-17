use std::sync::Arc;

use super::{FunctionMatchesValueObject, SearchFunctionsQuery, SearchFunctionsUseCase};
use crate::core::application::mod_test::{FakeHost, run_now};
use crate::core::application::port_errors::SettingsError;
use crate::core::domain::function_catalog_value_object::FunctionCatalogValueObject;
use crate::core::mod_test::two_sources;

fn search(
    catalog: Result<FunctionCatalogValueObject, SettingsError>,
    words: &str,
    source: Option<&str>,
) -> Result<FunctionMatchesValueObject, SettingsError> {
    let host = Arc::new(FakeHost {
        catalog,
        ..Default::default()
    });
    run_now(
        SearchFunctionsUseCase::new(host).execute(SearchFunctionsQuery {
            words: words.to_owned(),
            source: source.map(str::to_owned),
        }),
    )
}

fn names(matches: &FunctionMatchesValueObject) -> Vec<&str> {
    matches
        .functions
        .iter()
        .map(|function| function.id.as_str())
        .collect()
}

#[test]
fn all_sources_are_searched_and_the_missing_one_is_named() {
    let matches = search(Ok(two_sources()), "search issues", None).unwrap();

    assert_eq!(
        names(&matches),
        [
            "github.search_issues",
            "tracker.search_issues",
            "github.list_issues"
        ]
    );
    assert_eq!(matches.unavailable, two_sources().unavailable);
}

#[test]
fn one_source_can_be_searched_alone() {
    let matches = search(Ok(two_sources()), "search", Some("tracker")).unwrap();
    assert_eq!(names(&matches), ["tracker.search_issues"]);
}

#[test]
fn finding_nothing_names_the_connected_sources() {
    let matches = search(Ok(two_sources()), "weather", None).unwrap();

    assert_eq!(matches.functions, []);
    assert_eq!(matches.connected, ["github", "tracker"]);
    assert!(!matches.has_no_sources);
}

#[test]
fn without_any_source_the_search_says_so() {
    let matches = search(Ok(FunctionCatalogValueObject::default()), "issue", None).unwrap();
    assert!(matches.has_no_sources);
}

#[test]
fn a_mistake_in_the_settings_fails_the_search() {
    let error = SettingsError("line 2: unknown entry".to_owned());
    assert_eq!(search(Err(error.clone()), "issue", None), Err(error));
}
