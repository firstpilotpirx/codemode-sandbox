//! The line a script gets back.

use serde_json::json;

use crate::core::domain::function_call_value_object::{CallError, CallErrorKindEnum};

pub(crate) const MAX_ANSWER_BYTES: usize = 16 * 1024 * 1024;

/// The outcome of a call as one line; an answer is JSON text already.
pub(crate) fn line_of(outcome: Result<String, CallError>) -> String {
    outcome
        .and_then(require_short)
        .map_or_else(|error| error_line(&error), |answer| answer_line(&answer))
}

fn require_short(answer: String) -> Result<String, CallError> {
    let bytes = answer.len();
    if bytes > MAX_ANSWER_BYTES {
        return Err(CallError {
            kind: CallErrorKindEnum::LimitPassed,
            function: String::new(),
            message: format!("the answer has {bytes} bytes, the limit is {MAX_ANSWER_BYTES}"),
        });
    }
    Ok(answer)
}

fn answer_line(answer: &str) -> String {
    format!("{{\"ok\":{answer}}}\n")
}

fn error_line(error: &CallError) -> String {
    let kind = error.kind.to_string();
    let line = json!({"error": {"kind": kind, "message": error.message}});
    format!("{line}\n")
}

#[cfg(test)]
#[path = "call_response_test.rs"]
mod call_response_test;
