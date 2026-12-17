use super::{
    function_id_value_object::FunctionIdValueObject, json_text_value_object::JsonTextValueObject,
    waiting_time_value_object::WaitingTimeValueObject,
};

/// One call of a script.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FunctionCallValueObject {
    pub(crate) id: FunctionIdValueObject,
    pub(crate) arguments: JsonTextValueObject,
    pub(crate) waiting_time: WaitingTimeValueObject,
}

#[cfg(test)]
#[path = "function_call_value_object_test.rs"]
mod function_call_value_object_test;
