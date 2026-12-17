use super::descriptions_text;
use crate::core::application::describe_functions_use_case::{
    DescribedFunctionsValueObject, UnknownFunctionValueObject,
};
use crate::core::domain::function_description_value_object::{
    FunctionDescriptionValueObject, ParameterDescriptionValueObject,
};
use crate::core::domain::function_id_value_object::FunctionIdValueObject;
use crate::core::mod_test::two_sources;

fn parameter(name: &str, is_required: bool, meaning: &str) -> ParameterDescriptionValueObject {
    ParameterDescriptionValueObject {
        name: name.to_owned(),
        type_text: "str".to_owned(),
        is_required,
        meaning: meaning.to_owned(),
        call_form: None,
        original: None,
    }
}

fn description(parameters: Vec<ParameterDescriptionValueObject>) -> FunctionDescriptionValueObject {
    FunctionDescriptionValueObject {
        signature: "sdk.github.search_issues(query: str) -> Any".to_owned(),
        text: "Search issues in repositories".to_owned(),
        parameters,
        parameters_original: None,
        answer_original: None,
    }
}

fn found(found: Vec<FunctionDescriptionValueObject>) -> DescribedFunctionsValueObject {
    DescribedFunctionsValueObject {
        found,
        unknown: Vec::new(),
        unavailable: two_sources().unavailable,
        has_no_sources: false,
    }
}

#[test]
fn shows_the_signature_the_text_and_each_parameter_in_columns() {
    let described = found(vec![
        description(vec![
            parameter("query", true, "Search words in GitHub's syntax"),
            parameter("per_page", false, "Results per page, at most 100"),
            parameter("order", false, "Sort order"),
        ]),
        description(Vec::new()),
    ]);

    assert_eq!(
        descriptions_text(&described, "settings.toml"),
        [
            "sdk.github.search_issues(query: str) -> Any",
            "  Search issues in repositories",
            "  query     required  Search words in GitHub's syntax",
            "  per_page  optional  Results per page, at most 100",
            "  order     optional  Sort order",
            "",
            "sdk.github.search_issues(query: str) -> Any",
            "  Search issues in repositories"
        ]
        .join("\n")
    );
}

#[test]
fn shows_how_to_pass_a_name_python_cannot_write_and_the_original_text() {
    let difficult = ParameterDescriptionValueObject {
        call_form: Some("**{\"page-size\": 5}".to_owned()),
        original: Some("{\"$ref\": \"#\"}".to_owned()),
        ..parameter("page-size", false, "")
    };
    let described = found(vec![FunctionDescriptionValueObject {
        parameters_original: Some("{}".to_owned()),
        answer_original: Some("[]".to_owned()),
        ..description(vec![difficult])
    }]);

    assert_eq!(
        descriptions_text(&described, "settings.toml"),
        [
            "sdk.github.search_issues(query: str) -> Any",
            "  Search issues in repositories",
            "  page-size  optional",
            "    pass it as **{\"page-size\": 5}",
            "    as the source writes it: {\"$ref\": \"#\"}",
            "  parameters, as the source writes them: {}",
            "  answer, as the source writes it: []"
        ]
        .join("\n")
    );
}

#[test]
fn an_unknown_name_comes_with_the_closest_ones_and_the_missing_source() {
    let described = DescribedFunctionsValueObject {
        unknown: vec![
            UnknownFunctionValueObject {
                name: "github.search".to_owned(),
                closest: vec![
                    FunctionIdValueObject::new("github", "search_issues"),
                    FunctionIdValueObject::new("github", "list_issues"),
                ],
            },
            UnknownFunctionValueObject {
                name: "x".to_owned(),
                closest: Vec::new(),
            },
        ],
        ..found(Vec::new())
    };

    assert_eq!(
        descriptions_text(&described, "settings.toml"),
        [
            "github.search does not exist. Closest names: github.search_issues, github.list_issues",
            "",
            "x does not exist. Find the name with search_functions.",
            "",
            "Not available: source \"jira\" did not start: command not found: jira-mcp"
        ]
        .join("\n")
    );
}

#[test]
fn without_sources_the_text_says_how_to_add_one() {
    let described = DescribedFunctionsValueObject {
        has_no_sources: true,
        ..found(Vec::new())
    };

    let text = descriptions_text(&described, "~/settings.toml");

    assert!(text.starts_with("No source is connected."), "{text}");
}
