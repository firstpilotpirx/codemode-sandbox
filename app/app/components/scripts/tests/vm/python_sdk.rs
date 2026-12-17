//! The SDK and the runner inside a real VM.

use std::sync::Arc;

use crate::vm::{Answers, PreparedMac};
use anyhow::Result;
use scripts::{
    CallError, CallErrorKindEnum, FunctionCallValueObject, ScriptEndingEnum,
    ScriptResultValueObject,
};

const FAILED: ScriptEndingEnum = ScriptEndingEnum::Ended { exit_code: 1 };

const UNCAUGHT: [&str; 5] = [
    "Traceback (most recent call last):",
    "  File \"script.py\", line 2, in <module>",
    "    sdk.t.refuse()",
    "    ~~~~~~~~~~~~^^",
    "ToolError: t.refuse: Validation Failed: query is empty",
];
const NOT_CARRIED: &str = "\
t.echo: Object of type set is not JSON serializable
t.echo takes keyword arguments only
";

/// `t.refuse` is refused; every other function gives its name and its arguments.
fn functions(call: FunctionCallValueObject) -> Result<String, CallError> {
    if call.function == "t.refuse" {
        return Err(CallError {
            kind: CallErrorKindEnum::Refused,
            function: call.function,
            message: "Validation Failed: query is empty".to_owned(),
        });
    }
    Ok(format!("[\"{}\", {}]", call.function, call.arguments))
}

async fn run(code: &str) -> Result<ScriptResultValueObject> {
    let mac = PreparedMac::take().await?;
    mac.run_with_calls(code, Arc::new(Answers(functions))).await
}

#[tokio::test]
async fn a_call_passes_its_arguments_and_gives_the_answer() {
    let result = run("print(sdk.t.echo(query=\"é\", page=2, self=None))")
        .await
        .unwrap();

    assert_eq!(
        result.printed.text(),
        "['t.echo', {'query': 'é', 'page': 2, 'self': None}]\n"
    );
    assert!(result.is_success());
}

#[tokio::test]
async fn an_explicit_import_works_too() {
    let result = run("from sdk import ToolError, sdk\nprint(sdk.t.echo()[0], ToolError.__name__)")
        .await
        .unwrap();

    assert_eq!(result.printed.text(), "t.echo ToolError\n");
}

#[tokio::test]
async fn a_name_python_cannot_write_is_passed_all_the_same() {
    let result = run("print(sdk.t.echo(**{\"page-size\": 5, \"from\": 1})[1])")
        .await
        .unwrap();

    assert_eq!(result.printed.text(), "{'page-size': 5, 'from': 1}\n");
}

#[tokio::test]
async fn a_caught_error_names_the_function_the_kind_and_the_message() {
    let code = "\
try:
    sdk.t.refuse()
except ToolError as error:
    print(error.function, error.kind, error)
";

    let result = run(code).await.unwrap();

    assert_eq!(
        result.printed.text(),
        "t.refuse refused t.refuse: Validation Failed: query is empty\n"
    );
}

#[tokio::test]
async fn an_error_nobody_caught_shows_only_the_lines_of_the_script() {
    let result = run("print(\"one\")\nsdk.t.refuse()").await.unwrap();

    assert_eq!(result.ending, FAILED);
    assert_eq!(result.printed.text(), "one\n");
    let error = result.error_tail.text();
    assert_eq!(error.lines().collect::<Vec<_>>(), UNCAUGHT);
}

#[tokio::test]
async fn a_mistake_of_the_script_names_its_own_line() {
    let result = run("total = 1\n\nprint(totals)").await.unwrap();

    let error = result.error_tail.text();
    assert_eq!(result.ending, FAILED);
    assert!(
        error.starts_with("Traceback (most recent call last):\n  File \"script.py\", line 3"),
        "{error}"
    );
    assert!(error.contains("Did you mean: 'total'?"), "{error}");
}

#[tokio::test]
async fn a_script_python_cannot_read_names_the_line() {
    let result = run("print(1)\nprint(").await.unwrap();

    let error = result.error_tail.text();
    assert_eq!(result.ending, FAILED);
    assert!(error.contains("File \"script.py\", line 2"), "{error}");
    assert!(!error.contains("runner.py"), "{error}");
}

#[tokio::test]
async fn many_calls_at_once_each_get_their_own_answer() {
    let code = "\
from concurrent.futures import ThreadPoolExecutor
with ThreadPoolExecutor(8) as pool:
    answers = list(pool.map(lambda n: sdk.t.echo(n=n)[1][\"n\"], range(100)))
print(answers == list(range(100)))
";

    let result = run(code).await.unwrap();

    assert_eq!(result.printed.text(), "True\n");
}

#[tokio::test]
async fn a_value_the_channel_cannot_carry_and_a_bare_value_are_named() {
    let code = "\
for call in (lambda: sdk.t.echo(when={1}), lambda: sdk.t.echo(1)):
    try:
        call()
    except TypeError as error:
        print(error)
";

    let result = run(code).await.unwrap();

    assert_eq!(result.printed.text(), NOT_CARRIED);
}

#[tokio::test]
async fn a_request_past_the_limit_is_an_error_that_names_it() {
    let code = "\
try:
    sdk.t.echo(text=\"x\" * 2_000_000)
except ToolError as error:
    print(error.kind, error)
";

    let result = run(code).await.unwrap();

    let text = result.printed.text();
    assert!(text.starts_with("limit_passed t.echo: "), "{text}");
    assert!(text.contains("1048576"), "{text}");
}
