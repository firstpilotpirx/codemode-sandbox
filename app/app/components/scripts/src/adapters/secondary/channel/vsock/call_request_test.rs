//! Unit tests of reading a call.

use super::{MAX_REQUEST_BYTES, read_call};
use crate::core::domain::function_call_value_object::CallErrorKindEnum;

#[tokio::test]
async fn the_arguments_keep_their_order() {
    let line = b"{\"function\": \"t.echo\", \"arguments\": {\"b\": 1, \"a\": [2]}}\n";

    let call = read_call(line.as_slice()).await.unwrap();

    assert_eq!(call.function, "t.echo");
    assert_eq!(call.arguments, "{\"b\":1,\"a\":[2]}");
}

#[tokio::test]
async fn an_empty_connection_is_no_call() {
    let error = read_call(b"".as_slice()).await.unwrap_err();

    assert_eq!(error.kind, CallErrorKindEnum::BadRequest);
}

#[tokio::test]
async fn a_line_past_the_limit_is_refused() {
    let line = vec![b'x'; MAX_REQUEST_BYTES + 1];

    let error = read_call(line.as_slice()).await.unwrap_err();

    assert_eq!(error.kind, CallErrorKindEnum::LimitPassed);
}
