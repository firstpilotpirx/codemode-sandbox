//! Passes a script's calls on while the script has time.

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;

use crate::core::application::call_handler_service::CallHandlerService;
use crate::core::application::clock_service::ClockService;
use crate::core::application::functions_service::FunctionsService;
use crate::core::domain::function_call_value_object::{
    CallError, CallErrorKindEnum, FunctionCallValueObject,
};

/// What a script keeps of its time to hear that a source did not answer.
const TIME_TO_REPORT: Duration = Duration::from_millis(500);

/// The calls of one script, up to its deadline.
pub(crate) struct ScriptCallHandler {
    functions: Arc<dyn FunctionsService>,
    clock: Arc<dyn ClockService>,
    deadline: Duration,
}

impl ScriptCallHandler {
    pub(crate) fn new(
        functions: Arc<dyn FunctionsService>,
        clock: Arc<dyn ClockService>,
        time_limit: Duration,
    ) -> Self {
        let deadline = clock.now() + time_limit;
        Self {
            functions,
            clock,
            deadline,
        }
    }
}

#[async_trait]
impl CallHandlerService for ScriptCallHandler {
    async fn handle(&self, call: FunctionCallValueObject) -> Result<String, CallError> {
        let time_left = self
            .deadline
            .saturating_sub(self.clock.now())
            .saturating_sub(TIME_TO_REPORT);
        if time_left.is_zero() {
            return Err(CallError {
                kind: CallErrorKindEnum::NoAnswer,
                function: call.function,
                message: "the script has no time left for this call".to_owned(),
            });
        }
        self.functions.call(&call, time_left).await
    }
}

#[cfg(test)]
#[path = "script_call_handler_test.rs"]
mod script_call_handler_test;
