//! The line a script sends.

use serde::Deserialize;
use serde_json::{Map, Value};
use tokio::io::{self, AsyncBufRead, AsyncBufReadExt, AsyncRead, AsyncReadExt, BufReader};

use crate::core::domain::function_call_value_object::{
    CallError, CallErrorKindEnum, FunctionCallValueObject,
};

pub(crate) const MAX_REQUEST_BYTES: usize = 1024 * 1024;
const LINE_END: u8 = b'\n';

/// A call as JSON.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct CallRequest {
    function: String,
    arguments: Map<String, Value>,
}

/// Reads one call.
pub(crate) async fn read_call(
    stream: impl AsyncRead + Unpin + Send,
) -> Result<FunctionCallValueObject, CallError> {
    let mut stream = BufReader::new(stream);
    let line = next_part(&mut stream)
        .await
        .map_err(|error| no_call(&error))?;
    let call = require_short(&line).and_then(call_from);
    skip_rest(line, &mut stream).await;
    call
}

/// Reads to the end of the line, but never much more than a request may have.
async fn next_part(stream: &mut (impl AsyncBufRead + Unpin + Send)) -> io::Result<Vec<u8>> {
    let mut part = Vec::new();
    let most = u64::try_from(MAX_REQUEST_BYTES + 1).unwrap_or(u64::MAX);
    stream.take(most).read_until(LINE_END, &mut part).await?;
    Ok(part)
}

/// Throws the rest of the line away: a sender still busy would not see the refusal.
async fn skip_rest(line: Vec<u8>, stream: &mut (impl AsyncBufRead + Unpin + Send)) {
    let mut part = line;
    while is_unfinished(&part) {
        part = next_part(stream).await.unwrap_or_default();
    }
}

fn is_unfinished(part: &[u8]) -> bool {
    part.last().is_some_and(|last| *last != LINE_END)
}

fn require_short(line: &[u8]) -> Result<&[u8], CallError> {
    let text = line.strip_suffix(&[LINE_END]).unwrap_or(line);
    if text.len() > MAX_REQUEST_BYTES {
        return Err(too_long());
    }
    Ok(text)
}

fn call_from(line: &[u8]) -> Result<FunctionCallValueObject, CallError> {
    let request: CallRequest = serde_json::from_slice(line).map_err(|error| no_call(&error))?;
    Ok(FunctionCallValueObject {
        function: request.function,
        arguments: Value::Object(request.arguments).to_string(),
    })
}

fn no_call(reason: &impl ToString) -> CallError {
    CallError {
        kind: CallErrorKindEnum::BadRequest,
        function: String::new(),
        message: format!("this is no call: {}", reason.to_string()),
    }
}

fn too_long() -> CallError {
    CallError {
        kind: CallErrorKindEnum::LimitPassed,
        function: String::new(),
        message: format!("the parameters are longer than the limit of {MAX_REQUEST_BYTES} bytes"),
    }
}

#[cfg(test)]
#[path = "call_request_test.rs"]
mod call_request_test;
