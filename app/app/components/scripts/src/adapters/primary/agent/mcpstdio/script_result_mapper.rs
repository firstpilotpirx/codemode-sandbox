//! What the agent reads when a script ended or did not run.

use rmcp::model::{CallToolResult, ContentBlock};

use crate::core::application::run_script_use_case::RunScriptError;
use crate::core::domain::printed_output_value_object::PrintedOutputValueObject;
use crate::core::domain::script_result_value_object::{ScriptEndingEnum, ScriptResultValueObject};

const NOTHING_PRINTED: &str = "[The script ended well and printed nothing.]";
const PRINTED_BEFORE: &str = "Printed before the failure:";
const NOT_PREPARED: &str =
    "The files for running scripts are missing. Ask the user to run: codemode-sandbox setup";
const SANDBOX_LOST: &str = "The sandbox was lost while the script ran. This is not a mistake in \
                            the script; run it again.";

/// Only exit code 0 is a success.
pub(super) fn script_answer(result: &ScriptResultValueObject) -> CallToolResult {
    if result.ending == (ScriptEndingEnum::Ended { exit_code: 0 }) {
        CallToolResult::success(parts(success_text(&result.printed), &result.printed))
    } else {
        CallToolResult::error(parts(failure_text(result), &result.printed))
    }
}

pub(super) fn not_run_answer(error: &RunScriptError) -> CallToolResult {
    let text = if matches!(error, RunScriptError::NotPrepared) {
        NOT_PREPARED.to_owned()
    } else {
        format!("The script did not run: {error}")
    };
    CallToolResult::error(vec![ContentBlock::text(text)])
}

/// The text, and a part of its own for a cut, so the output stays exactly what was printed.
fn parts(text: String, printed: &PrintedOutputValueObject) -> Vec<ContentBlock> {
    let mut parts = vec![ContentBlock::text(text)];
    if printed.is_cut() {
        parts.push(ContentBlock::text(format!(
            "[Cut: the script printed {} bytes, the limit is {}. Print less.]",
            printed.total_bytes(),
            printed.limit()
        )));
    }
    parts
}

fn success_text(printed: &PrintedOutputValueObject) -> String {
    if printed.is_empty() {
        NOTHING_PRINTED.to_owned()
    } else {
        printed.text()
    }
}

fn failure_text(result: &ScriptResultValueObject) -> String {
    let mut text = ending_text(&result.ending);
    push_lines(&mut text, &result.error_tail.text());
    if !result.printed.is_empty() {
        push_lines(&mut text, PRINTED_BEFORE);
        push_lines(&mut text, &result.printed.text());
    }
    text
}

fn push_lines(text: &mut String, lines: &str) {
    if !lines.is_empty() {
        text.push('\n');
        text.push_str(lines.trim_end());
    }
}

fn ending_text(ending: &ScriptEndingEnum) -> String {
    if let ScriptEndingEnum::Ended { exit_code } = ending {
        return format!("The script failed (exit code {exit_code}).");
    }
    if let ScriptEndingEnum::TimeLimitReached { limit } = ending {
        let seconds = limit.as_secs();
        return format!(
            "The script was stopped: it ran longer than its limit of {seconds} seconds."
        );
    }
    SANDBOX_LOST.to_owned()
}

#[cfg(test)]
#[path = "script_result_mapper_test.rs"]
mod script_result_mapper_test;
