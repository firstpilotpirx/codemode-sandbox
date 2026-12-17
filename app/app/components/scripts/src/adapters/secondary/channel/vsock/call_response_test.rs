//! Unit tests of the answer's line.

use super::line_of;
use crate::core::domain::function_call_value_object::{CallError, CallErrorKindEnum};

#[test]
fn an_answer_stands_in_the_line_as_it_came() {
    assert_eq!(line_of(Ok("[1, 2]".to_owned())), "{\"ok\":[1, 2]}\n");
}

#[test]
fn an_error_is_one_line_whatever_its_message_holds() {
    let error = CallError {
        kind: CallErrorKindEnum::Refused,
        function: "t.f".to_owned(),
        message: "two\nlines".to_owned(),
    };

    assert_eq!(
        line_of(Err(error)),
        "{\"error\":{\"kind\":\"refused\",\"message\":\"two\\nlines\"}}\n"
    );
}
