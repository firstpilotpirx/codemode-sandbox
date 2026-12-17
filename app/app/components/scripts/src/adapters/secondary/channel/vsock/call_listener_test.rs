//! Unit tests of the refusal; the integration test of the service covers real connections.

use super::too_many;
use crate::core::domain::function_call_value_object::CallErrorKindEnum;

#[test]
fn the_refusal_names_the_limit() {
    let error = too_many();

    assert_eq!(error.kind, CallErrorKindEnum::LimitPassed);
    assert!(error.message.contains("16"));
}
