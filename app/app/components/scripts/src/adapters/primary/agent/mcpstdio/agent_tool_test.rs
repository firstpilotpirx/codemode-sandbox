use rmcp::model::CallToolResult;
use serde_json::json;

use super::super::mod_test::{arguments, texts};
use super::{ToolRefusal, request_from, tool_list};
use crate::core::application::describe_functions_use_case::MAX_DESCRIBED;

#[test]
fn offers_three_tools_with_a_description_each() {
    let tools = tool_list().unwrap();

    let names: Vec<_> = tools.iter().map(|tool| tool.name.as_ref()).collect();
    assert_eq!(
        names,
        ["search_functions", "describe_functions", "run_script"]
    );
    assert!(tools.iter().all(|tool| tool.description.is_some()));
}

#[test]
fn run_script_shows_an_example_of_six_lines_with_a_loop_and_print() {
    let tools = tool_list().unwrap();

    let description = tools[2].description.as_deref().unwrap();
    let (_, example) = description.split_once("Example:\n\n").unwrap();
    assert_eq!(example.lines().count(), 6, "{example}");
    assert!(example.contains("for page in"), "{example}");
    assert!(example.contains("print("), "{example}");
}

#[test]
fn the_most_names_to_describe_is_the_one_of_the_use_case() {
    let tools = tool_list().unwrap();

    let names = &tools[1].input_schema["properties"]["names"];
    assert_eq!(names["maxItems"], json!(MAX_DESCRIBED));
}

#[test]
fn wrong_arguments_are_refused_with_the_reason() {
    let refusal = request_from::<Vec<String>>(arguments(json!({}))).unwrap_err();

    assert!(
        refusal.0.starts_with("The arguments are wrong: "),
        "{refusal:?}"
    );
}

#[test]
fn a_refusal_is_an_error_the_agent_can_read() {
    let answer = CallToolResult::from(ToolRefusal("no".to_owned()));

    assert_eq!(answer.is_error, Some(true));
    assert_eq!(texts(&answer), ["no"]);
}
