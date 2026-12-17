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
    tool_mapper::tool_from,
};
use crate::core::domain::{
    function_catalog_value_object::FunctionCatalogValueObject,
    source_settings_value_object::SourceSettingsValueObject,
    source_unavailable_error::SourceUnavailableError, tool_value_object::ToolValueObject,
};

/// An answer of 16 MiB may come twice, as text and in structured form, with signs escaped.
const LONGEST_LINE: usize = 64 * 1024 * 1024;
const MOST_PAGES: usize = 64;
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
        let (mut process, pipes) = SourceProcess::start(settings, host)?;
        match meet(pipes).await {
            Ok((service, tools)) => {
                let catalog = FunctionCatalogValueObject::of_tools(&settings.name, tools);
                Ok(Self {
                    process,
                    service,
                    catalog: Arc::new(catalog),
                })
            }
            Err(reason) => {
                let ended = process.end_status().await;
                let reason =
                    ended.map_or(reason, |status| format!("it ended at its start ({status})"));
                process.end().await;
                Err(SourceUnavailableError(reason))
            }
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

async fn meet(
    pipes: SourcePipes,
) -> Result<(RunningService<RoleClient, ()>, Vec<ToolValueObject>), String> {
    let transport =
        AsyncRwTransport::new_client(pipes.output, pipes.input).with_max_line_length(LONGEST_LINE);
    let service = ()
        .serve(transport)
        .await
        .map_err(|error| format!("it does not answer as an MCP server: {error}"))?;
    let tools = tools_of(service.peer()).await?;
    Ok((service, tools))
}

/// Reads the list entry by entry, so a tool in a form the library does not know hides no other.
async fn tools_of(peer: &Peer<RoleClient>) -> Result<Vec<ToolValueObject>, String> {
    let mut tools = Vec::new();
    let mut cursor = None;
    for _ in 0..MOST_PAGES {
        let params = PaginatedRequestParams::default().with_cursor(cursor);
        let request = ClientRequest::ListToolsRequest(ListToolsRequest::with_param(params));
        let page = peer
            .send_request(request)
            .await
            .map_err(|error| format!("it did not tell its functions: {error}"))?;
        let page = list_of(page)?;
        tools.extend(
            page["tools"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(tool_from),
        );
        cursor = page["nextCursor"].as_str().map(str::to_owned);
        if cursor.is_none() {
            return Ok(tools);
        }
    }
    Err("its list of functions does not end".to_owned())
}

fn list_of(page: ServerResult) -> Result<Value, String> {
    let page = serde_json::to_value(page).map_err(|error| error.to_string())?;
    if page["tools"].is_array() {
        Ok(page)
    } else {
        Err("it did not answer with a list of functions".to_owned())
    }
}

#[cfg(test)]
#[path = "source_connection_test.rs"]
mod source_connection_test;
