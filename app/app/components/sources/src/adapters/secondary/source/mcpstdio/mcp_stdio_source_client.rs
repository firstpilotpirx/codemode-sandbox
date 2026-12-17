use std::{collections::BTreeMap, sync::Arc};

use async_trait::async_trait;
use rmcp::{
    ServiceError,
    model::{CallToolRequestParams, CallToolResult},
};
use serde_json::{Map, Value};
use tokio::{sync::Mutex, task::JoinHandle, time::timeout};

use super::{answer_mapper::answer_from, source_connection::LiveSource, source_slot::SourceSlot};
use crate::core::{
    application::source_service::SourceService,
    domain::{
        function_call_error::FunctionCallError,
        function_call_error_kind_enum::FunctionCallErrorKindEnum as Kind,
        function_call_value_object::FunctionCallValueObject,
        function_value_object::FunctionValueObject, json_text_value_object::JsonTextValueObject,
        source_functions_value_object::SourceFunctionsValueObject,
        source_name_value_object::SourceNameValueObject,
        source_settings_value_object::SourceSettingsValueObject,
        source_unavailable_error::SourceUnavailableError,
        waiting_time_value_object::WaitingTimeValueObject,
    },
};

/// Runs the sources as MCP servers over stdio.
pub(crate) struct McpStdioSourceClient {
    /// The host's variables, values included: never shown.
    environment: Arc<BTreeMap<String, String>>,
    slots: Mutex<Slots>,
}

#[derive(Default)]
struct Slots {
    closed: bool,
    by_name: BTreeMap<String, Arc<SourceSlot>>,
}

/// Why a call failed, before the function's name is added.
type Failure = (Kind, String);

type ToldFunctions = Result<Vec<FunctionValueObject>, SourceUnavailableError>;
type AskedFunctions = JoinHandle<ToldFunctions>;

impl McpStdioSourceClient {
    pub(crate) fn new(environment: BTreeMap<String, String>) -> Self {
        Self {
            environment: Arc::new(environment),
            slots: Mutex::default(),
        }
    }

    async fn slot(
        &self,
        source: &SourceSettingsValueObject,
    ) -> Result<Arc<SourceSlot>, SourceUnavailableError> {
        let mut slots = self.slots.lock().await;
        if slots.closed {
            return Err(SourceUnavailableError("the program ends".to_owned()));
        }
        let slot = slots
            .by_name
            .entry(source.name.to_string())
            .or_insert_with(|| Arc::new(SourceSlot::new(source.clone())));
        Ok(slot.clone())
    }

    async fn answer(
        &self,
        source: &SourceSettingsValueObject,
        call: &FunctionCallValueObject,
    ) -> Result<JsonTextValueObject, Failure> {
        let arguments = arguments_of(call)?;
        let slot = self.slot_for_call(source).await?;
        self.answer_in_time(&slot, call, arguments).await
    }

    async fn slot_for_call(
        &self,
        source: &SourceSettingsValueObject,
    ) -> Result<Arc<SourceSlot>, Failure> {
        self.slot(source)
            .await
            .map_err(|reason| unavailable(&source.name, &reason))
    }

    async fn answer_in_time(
        &self,
        slot: &SourceSlot,
        call: &FunctionCallValueObject,
        arguments: Map<String, Value>,
    ) -> Result<JsonTextValueObject, Failure> {
        let answer = ask_source(slot, &self.environment, call, arguments);
        timeout(call.waiting_time.duration(), answer)
            .await
            .unwrap_or_else(|_| {
                let name = &slot.settings().name;
                let waited = call.waiting_time;
                let message = format!("source \"{name}\" did not answer within {waited}");
                Err((Kind::SourceTimeout, message))
            })
    }

    /// Asks one source in the background, so that all are asked at once.
    async fn start_asking(&self, source: &SourceSettingsValueObject) -> AskedFunctions {
        let slot = self.slot(source).await;
        let environment = self.environment.clone();
        let waiting_time = WaitingTimeValueObject::for_start(source.call_timeout);
        tokio::spawn(async move { functions_of(&*slot?, &environment, waiting_time).await })
    }
}

#[async_trait]
impl SourceService for McpStdioSourceClient {
    async fn keep_only(&self, sources: &[SourceSettingsValueObject]) {
        let mut left = Vec::new();
        self.slots.lock().await.by_name.retain(|_, slot| {
            let kept = sources.contains(slot.settings());
            if !kept {
                left.push(slot.clone());
            }
            kept
        });
        retire(left).await;
    }

    async fn functions(
        &self,
        sources: &[SourceSettingsValueObject],
    ) -> Vec<SourceFunctionsValueObject> {
        let mut asked = Vec::with_capacity(sources.len());
        for source in sources {
            asked.push((source.name.clone(), self.start_asking(source).await));
        }
        let mut told = Vec::with_capacity(asked.len());
        for (source, functions) in asked {
            told.push(told_by(source, functions).await);
        }
        told
    }

    async fn call(
        &self,
        source: &SourceSettingsValueObject,
        call: FunctionCallValueObject,
    ) -> Result<JsonTextValueObject, FunctionCallError> {
        self.answer(source, &call)
            .await
            .map_err(|(kind, message)| FunctionCallError {
                kind,
                function: call.id.to_string(),
                message,
            })
    }

    async fn close(&self) {
        let mut slots = self.slots.lock().await;
        slots.closed = true;
        let running = std::mem::take(&mut slots.by_name);
        drop(slots);
        retire(running.into_values().collect()).await;
    }
}

fn arguments_of(call: &FunctionCallValueObject) -> Result<Map<String, Value>, Failure> {
    serde_json::from_str(call.arguments.as_str()).map_err(|_| {
        (
            Kind::InvalidArguments,
            "the arguments are not a JSON object".to_owned(),
        )
    })
}

fn unavailable(source: &SourceNameValueObject, reason: &SourceUnavailableError) -> Failure {
    (
        Kind::SourceUnavailable,
        format!("source \"{source}\" did not start: {reason}"),
    )
}

async fn functions_of(
    slot: &SourceSlot,
    environment: &BTreeMap<String, String>,
    waiting_time: WaitingTimeValueObject,
) -> ToldFunctions {
    let live = timeout(waiting_time.duration(), slot.live(environment))
        .await
        .unwrap_or_else(|_| {
            let reason = format!("it did not answer within {waiting_time}");
            Err(SourceUnavailableError(reason))
        })?;
    Ok(live.catalog.functions().to_vec())
}

async fn told_by(
    source: SourceNameValueObject,
    functions: AskedFunctions,
) -> SourceFunctionsValueObject {
    let functions = functions
        .await
        .unwrap_or_else(|error| Err(SourceUnavailableError(error.to_string())));
    SourceFunctionsValueObject { source, functions }
}

async fn ask_source(
    slot: &SourceSlot,
    environment: &BTreeMap<String, String>,
    call: &FunctionCallValueObject,
    arguments: Map<String, Value>,
) -> Result<JsonTextValueObject, Failure> {
    let name = &slot.settings().name;
    let live = slot
        .live(environment)
        .await
        .map_err(|reason| unavailable(name, &reason))?;
    ask(live, name, call, arguments).await
}

/// Sends the call once. A source that dies now may have done the work, so it is not asked again.
async fn ask(
    live: LiveSource,
    source: &SourceNameValueObject,
    call: &FunctionCallValueObject,
    arguments: Map<String, Value>,
) -> Result<JsonTextValueObject, Failure> {
    let tool = tool_name(&live, source, call)?;
    let request = CallToolRequestParams::new(tool).with_arguments(arguments);
    let result = live.peer.call_tool(request).await;
    answer_or_failure(source, result)
}

fn tool_name(
    live: &LiveSource,
    source: &SourceNameValueObject,
    call: &FunctionCallValueObject,
) -> Result<String, Failure> {
    let function = live.catalog.find(&call.id).ok_or_else(|| {
        let message = format!("source \"{source}\" has no such function");
        (Kind::UnknownFunction, message)
    })?;
    Ok(function.tool.name.clone())
}

fn answer_or_failure(
    source: &SourceNameValueObject,
    result: Result<CallToolResult, ServiceError>,
) -> Result<JsonTextValueObject, Failure> {
    let result = result.map_err(|error| failure(source, error))?;
    answer_from(result).map_err(refused)
}

fn refused(message: String) -> Failure {
    (Kind::SourceError, message)
}

fn failure(source: &SourceNameValueObject, error: ServiceError) -> Failure {
    if let ServiceError::McpError(refusal) = error {
        return (Kind::SourceError, refusal.message.into_owned());
    }
    if matches!(
        error,
        ServiceError::TransportClosed | ServiceError::TransportSend(_)
    ) {
        let message = format!("source \"{source}\" ended before it answered");
        return (Kind::SourceUnavailable, message);
    }
    (
        Kind::SourceError,
        format!("source \"{source}\" gave no usable answer: {error}"),
    )
}

/// Ends all these sources at once.
async fn retire(slots: Vec<Arc<SourceSlot>>) {
    let ending: Vec<_> = slots
        .into_iter()
        .map(|slot| tokio::spawn(async move { slot.retire().await }))
        .collect();
    for ended in ending {
        ended.await.ok();
    }
}

#[cfg(test)]
#[path = "mcp_stdio_source_client_test.rs"]
mod mcp_stdio_source_client_test;
