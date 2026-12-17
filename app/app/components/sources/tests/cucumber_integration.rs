//! Runs the slice and component scenarios of `tests/features/`.

mod steps;
mod support;

use cucumber::World;
use sources::{FunctionCallError, FunctionListResponse, SettingsMistakeError};

use support::TestSources;

/// What one scenario knows.
#[derive(Debug, Default, World)]
pub(crate) struct SourcesWorld {
    pub(crate) sources: Option<TestSources>,
    pub(crate) function: String,
    pub(crate) arguments: String,
    pub(crate) answer: Option<Result<String, FunctionCallError>>,
    pub(crate) took: std::time::Duration,
    pub(crate) list: Option<FunctionListResponse>,
    pub(crate) mistake: Option<SettingsMistakeError>,
}

#[tokio::main]
async fn main() {
    SourcesWorld::cucumber()
        .fail_on_skipped()
        .filter_run_and_exit("tests/features", |feature, _, scenario| {
            !feature
                .tags
                .iter()
                .chain(&scenario.tags)
                .any(|tag| tag == "wip")
        })
        .await;
}
