use std::sync::Arc;

use super::source_service::SourceService;

/// Ends every source when the program ends.
pub(crate) struct CloseSourcesUseCase {
    sources: Arc<dyn SourceService>,
}

impl CloseSourcesUseCase {
    pub(crate) fn new(sources: Arc<dyn SourceService>) -> Self {
        Self { sources }
    }

    pub(crate) async fn execute(&self) {
        self.sources.close().await;
    }
}

#[cfg(test)]
#[path = "close_sources_use_case_test.rs"]
mod close_sources_use_case_test;
