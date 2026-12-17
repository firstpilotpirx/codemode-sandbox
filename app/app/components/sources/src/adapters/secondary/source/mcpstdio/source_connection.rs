use std::{collections::BTreeMap, sync::Arc, time::Duration};

use rmcp::{
    Peer, RoleClient, ServiceExt,
    model::{ClientRequest, ListToolsRequest, PaginatedRequestParams, ServerResult},
    service::RunningService,
    transport::async_rw::AsyncRwTransport,
};
use serde_json::Value;

use super::{
    source_process::{SourcePipes, SourceProcess},
    tool_pages::ToolPages,
};
use crate::core::domain::{
    function_catalog_value_object::FunctionCatalogValueObject,
    source_name_value_object::SourceNameValueObject,
    source_settings_value_object::SourceSettingsValueObject,
    source_unavailable_error::SourceUnavailableError, tool_value_object::ToolValueObject,
};

/// An answer of 16 MiB may come twice, as text and in structured form, with signs escaped.
const LONGEST_LINE: usize = 64 * 1024 * 1024;
const TIME_TO_CLOSE: Duration = Duration::from_secs(1);

/// A source that runs and has told its functions.
pub(super) struct SourceConnection {
    process: SourceProcess,
    service: RunningService<RoleClient, ()>,
    catalog: Arc<FunctionCatalogValueObject>,
}

/// What a call needs of a running source.
#[derive(Clone)]
pub(super) struct LiveSource {
    pub(super) peer: Peer<RoleClient>,
    pub(super) catalog: Arc<FunctionCatalogValueObject>,
}

impl SourceConnection {
    pub(super) async fn start(
        settings: &SourceSettingsValueObject,
        host: &BTreeMap<String, String>,
    ) -> Result<Self, SourceUnavailableError> {
        let (process, pipes) = SourceProcess::start(settings, host)?;
        Self::of_process(process, pipes, &settings.name).await
    }

    async fn of_process(
        process: SourceProcess,
        pipes: SourcePipes,
        source: &SourceNameValueObject,
    ) -> Result<Self, SourceUnavailableError> {
        match meet(pipes).await {
            Ok((service, tools)) => Ok(Self {
                process,
                service,
                catalog: Arc::new(FunctionCatalogValueObject::of_tools(source, tools)),
            }),
            Err(reason) => Err(failed_start(process, reason).await),
        }
    }

    pub(super) fn is_alive(&mut self) -> bool {
        !self.process.has_ended() && !self.service.is_transport_closed()
    }

    pub(super) fn live(&self) -> LiveSource {
        LiveSource {
            peer: self.service.peer().clone(),
            catalog: self.catalog.clone(),
        }
    }

    /// Closes the source's input, which asks it to end, then ends its process group.
    pub(super) async fn end(mut self) {
        self.service.close_with_timeout(TIME_TO_CLOSE).await.ok();
        self.process.end().await;
    }
}

/// Ends a process that did not become a source; one that ended by itself says why better than `reason`.
async fn failed_start(mut process: SourceProcess, reason: String) -> SourceUnavailableError {
    let ended = process.end_status().await;
    process.end().await;
    let reason = ended.map_or(reason, |status| format!("it ended at its start ({status})"));
    SourceUnavailableError(reason)
}

async fn meet(
    pipes: SourcePipes,
) -> Result<(RunningService<RoleClient, ()>, Vec<ToolValueObject>), String> {
    let service = service_over(pipes).await?;
    let tools = tools_of(service.peer()).await?;
    Ok((service, tools))
}

async fn service_over(pipes: SourcePipes) -> Result<RunningService<RoleClient, ()>, String> {
    let transport =
        AsyncRwTransport::new_client(pipes.output, pipes.input).with_max_line_length(LONGEST_LINE);
    ().serve(transport)
        .await
        .map_err(|error| format!("it does not answer as an MCP server: {error}"))
}

async fn tools_of(peer: &Peer<RoleClient>) -> Result<Vec<ToolValueObject>, String> {
    let mut pages = ToolPages::default();
    while pages.goes_on() {
        pages.add(&page_after(peer, pages.cursor()).await?);
    }
    pages.into_tools()
}

async fn page_after(peer: &Peer<RoleClient>, cursor: Option<String>) -> Result<Value, String> {
    let params = PaginatedRequestParams::default().with_cursor(cursor);
    let request = ClientRequest::ListToolsRequest(ListToolsRequest::with_param(params));
    let page = peer
        .send_request(request)
        .await
        .map_err(|error| format!("it did not tell its functions: {error}"))?;
    list_of(page)
}

fn list_of(page: ServerResult) -> Result<Value, String> {
    serde_json::to_value(page)
        .map_err(|error| error.to_string())
        .and_then(with_tools)
}

fn with_tools(page: Value) -> Result<Value, String> {
    if page["tools"].is_array() {
        Ok(page)
    } else {
        Err("it did not answer with a list of functions".to_owned())
    }
}

#[cfg(test)]
#[path = "source_connection_test.rs"]
mod source_connection_test;
