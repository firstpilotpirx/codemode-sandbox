use std::sync::Arc;

use super::{
    DescribeFunctionsError, DescribeFunctionsQuery, DescribeFunctionsUseCase,
    DescribedFunctionsValueObject, MAX_DESCRIBED,
};
use crate::core::application::mod_test::{FakeHost, run_now};
use crate::core::application::port_errors::SettingsError;
use crate::core::mod_test::two_sources;

fn describe(
    host: FakeHost,
    names: &[&str],
) -> Result<DescribedFunctionsValueObject, DescribeFunctionsError> {
    let query = DescribeFunctionsQuery {
        names: names.iter().map(|&name| name.to_owned()).collect(),
    };
    run_now(DescribeFunctionsUseCase::new(Arc::new(host)).execute(query))
}

fn host() -> FakeHost {
    FakeHost {
        catalog: Ok(two_sources()),
        ..Default::default()
    }
}

#[test]
fn only_the_named_functions_are_described_in_their_order() {
    let described = describe(host(), &["tracker.search_issues", "github.list_issues"]).unwrap();

    let signatures: Vec<_> = described
        .found
        .iter()
        .map(|function| function.signature.as_str())
        .collect();
    assert_eq!(
        signatures,
        [
            "sdk.tracker.search_issues(**parameters: Any) -> Any",
            "sdk.github.list_issues(**parameters: Any) -> Any",
        ]
    );
    assert_eq!(described.unknown, []);
    assert_eq!(described.unavailable, two_sources().unavailable);
}

#[test]
fn a_misspelled_name_gets_the_closest_ones() {
    let described = describe(host(), &["github.search_issuez"]).unwrap();

    assert_eq!(described.found, []);
    let unknown = &described.unknown[0];
    assert_eq!(unknown.name, "github.search_issuez");
    assert_eq!(unknown.closest[0].as_str(), "github.search_issues");
}

#[test]
fn no_name_and_too_many_names_are_refused() {
    for count in [0, MAX_DESCRIBED + 1] {
        let names = vec!["github.list_issues"; count];
        assert_eq!(
            describe(host(), &names),
            Err(DescribeFunctionsError::WrongCount(count))
        );
    }
}

#[test]
fn a_mistake_in_the_settings_fails_the_description() {
    let error = SettingsError("line 2: unknown entry".to_owned());
    let host = FakeHost {
        catalog: Err(error.clone()),
        ..Default::default()
    };
    assert_eq!(
        describe(host, &["github.list_issues"]),
        Err(DescribeFunctionsError::Settings(error))
    );
}
