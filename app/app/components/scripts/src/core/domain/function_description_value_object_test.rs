use super::FunctionDescriptionValueObject;
use crate::core::domain::function_value_object::FunctionValueObject;
use crate::core::domain::schema_value_object::SchemaValueObject as Schema;
use crate::core::mod_test::function;
use crate::core::mod_test::{list, object, of_type, text};

fn describe(parameters: Option<Schema>) -> FunctionDescriptionValueObject {
    FunctionDescriptionValueObject::of(&FunctionValueObject {
        parameters,
        ..function("search_issues", "Search issues in repositories")
    })
}

fn parameters(properties: Vec<(&str, Schema)>, required: &[&str]) -> Schema {
    object(vec![
        ("type", text("object")),
        ("properties", object(properties)),
        (
            "required",
            list(required.iter().map(|name| text(name)).collect()),
        ),
    ])
}

#[test]
fn the_signature_names_types_and_what_is_optional() {
    let order = object(vec![("enum", list(vec![text("asc"), text("desc")]))]);
    let described = describe(Some(parameters(
        vec![
            ("order", order),
            ("query", of_type("string")),
            ("per_page", of_type("integer")),
        ],
        &["query"],
    )));

    assert_eq!(
        described.signature,
        concat!(
            "sdk.github.search_issues(query: str, ",
            r#"order: Literal["asc", "desc"] = ..., per_page: int = ...) -> Any"#
        )
    );
    assert_eq!(described.text, "Search issues in repositories");
}

#[test]
fn a_parameter_keeps_its_meaning_on_one_line() {
    let query = object(vec![
        ("type", text("string")),
        ("description", text("Search words\n  in GitHub's syntax")),
    ]);
    let described = describe(Some(parameters(vec![("query", query)], &["query"])));
    let query = &described.parameters[0];

    assert_eq!(query.name, "query");
    assert!(query.is_required);
    assert_eq!(query.meaning, "Search words in GitHub's syntax");
    assert_eq!(query.call_form, None);
}

#[test]
fn a_name_python_cannot_write_is_passed_in_a_map() {
    let described = describe(Some(parameters(
        vec![
            ("page-size", of_type("integer")),
            ("from", of_type("string")),
            ("query", of_type("string")),
        ],
        &["from", "query"],
    )));

    assert_eq!(
        described.signature,
        r#"sdk.github.search_issues(query: str, **{"from": str, "page-size": int}) -> Any"#
    );
    let forms: Vec<_> = described
        .parameters
        .iter()
        .map(|parameter| parameter.call_form.as_deref())
        .collect();
    assert_eq!(
        forms,
        [
            None,
            Some(r#"**{"from": "text"}"#),
            Some(r#"**{"page-size": 5}"#)
        ]
    );
}

#[test]
fn a_parameter_that_refers_to_itself_does_not_hide_the_others() {
    let itself = object(vec![("$ref", text("#/properties/filter"))]);
    let described = describe(Some(parameters(
        vec![("filter", itself), ("query", of_type("string"))],
        &[],
    )));

    assert_eq!(
        described.signature,
        "sdk.github.search_issues(filter: Any = ..., query: str = ...) -> Any"
    );
    assert!(described.parameters[0].original.is_some());
    assert_eq!(described.parameters[1].original, None);
}

#[test]
fn a_function_without_a_schema_takes_anything() {
    assert_eq!(
        describe(None).signature,
        "sdk.github.search_issues(**parameters: Any) -> Any"
    );
}

#[test]
fn a_function_without_parameters_takes_nothing() {
    assert_eq!(
        describe(Some(of_type("object"))).signature,
        "sdk.github.search_issues() -> Any"
    );
}

#[test]
fn parameters_behind_a_reference_are_found() {
    let schema = object(vec![
        ("$ref", text("#/$defs/Input")),
        (
            "$defs",
            object(vec![(
                "Input",
                parameters(vec![("query", of_type("string"))], &["query"]),
            )]),
        ),
    ]);
    assert_eq!(
        describe(Some(schema)).signature,
        "sdk.github.search_issues(query: str) -> Any"
    );
}

#[test]
fn parameters_without_names_keep_the_sources_text() {
    let schema = object(vec![("anyOf", list(vec![of_type("object")]))]);
    let described = describe(Some(schema.clone()));

    assert_eq!(
        described.signature,
        "sdk.github.search_issues(**parameters: Any) -> Any"
    );
    assert_eq!(described.parameters_original, Some(schema.to_string()));
}

#[test]
fn the_shape_of_the_answer_is_shown_when_the_source_states_it() {
    let answer = parameters(vec![("total", of_type("integer"))], &["total"]);
    let described = FunctionDescriptionValueObject::of(&FunctionValueObject {
        parameters: Some(of_type("object")),
        answer: Some(answer.clone()),
        ..function("count", "")
    });

    assert_eq!(described.signature, "sdk.github.count() -> dict[str, Any]");
    assert_eq!(described.answer_original, Some(answer.to_string()));
}
