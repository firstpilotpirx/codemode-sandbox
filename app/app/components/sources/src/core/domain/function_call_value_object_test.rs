use std::time::Duration;

use super::{
    FunctionCallValueObject, FunctionIdValueObject, JsonTextValueObject, WaitingTimeValueObject,
};

#[test]
fn calls_with_other_arguments_differ() {
    let call = |arguments: &str| FunctionCallValueObject {
        id: FunctionIdValueObject::from("github.get_issue".to_owned()),
        arguments: JsonTextValueObject::from_checked(arguments.to_owned()),
        waiting_time: WaitingTimeValueObject::for_start(Duration::from_secs(30)),
    };

    assert_ne!(call("{}"), call(r#"{"number":1}"#));
}
