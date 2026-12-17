use rmcp::model::{CallToolResult, ContentBlock};
use serde_json::json;

use super::{JsonTextValueObject, answer_from};

fn answer(result: CallToolResult) -> String {
    answer_from(result)
        .map(JsonTextValueObject::into_text)
        .unwrap()
}

fn text_answer(text: &str) -> String {
    answer(CallToolResult::success(vec![ContentBlock::text(text)]))
}

#[test]
fn structured_content_goes_before_the_text() {
    let mut result = CallToolResult::structured(json!({ "total": 2 }));
    result.content = vec![ContentBlock::text("two")];

    assert_eq!(answer(result), r#"{"total":2}"#);
}

#[test]
fn a_text_that_is_an_object_or_a_list_is_read() {
    assert_eq!(
        text_answer("{\n  \"b\": 1,\n  \"a\": [2]\n}"),
        r#"{"b":1,"a":[2]}"#
    );
    assert_eq!(text_answer(" [1, 2] "), "[1,2]");
}

#[test]
fn any_other_text_stays_text() {
    assert_eq!(text_answer("123"), r#""123""#);
    assert_eq!(text_answer("true"), r#""true""#);
    assert_eq!(text_answer("[not a list"), r#""[not a list""#);
    assert_eq!(text_answer("two\nlines"), r#""two\nlines""#);
}

#[test]
fn several_parts_come_as_a_list() {
    let result = CallToolResult::success(vec![ContentBlock::text("a"), ContentBlock::text("[1]")]);

    assert_eq!(
        answer(result),
        r#"[{"type":"text","text":"a"},{"type":"text","text":"[1]"}]"#
    );
}

#[test]
fn an_answer_without_parts_is_an_empty_list() {
    assert_eq!(answer(CallToolResult::success(Vec::new())), "[]");
}

#[test]
fn a_refused_call_gives_the_text_of_the_source() {
    let refused = |texts: &[&str]| {
        let parts = texts.iter().copied().map(ContentBlock::text).collect();
        answer_from(CallToolResult::error(parts)).unwrap_err()
    };

    assert_eq!(
        refused(&["Validation Failed", "query is empty"]),
        "Validation Failed\nquery is empty"
    );
    assert_eq!(
        refused(&[]),
        "the source refused the call and gave no reason"
    );
}

#[test]
fn a_refusal_in_structured_form_is_shown_too() {
    let mut result = CallToolResult::structured_error(json!({ "code": 7 }));
    result.content = Vec::new();

    assert_eq!(answer_from(result), Err(r#"{"code":7}"#.to_owned()));
}
