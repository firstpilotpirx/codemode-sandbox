//! Runs the scenarios of `tests/features/` on the built program.
//!
//! `SUT_BIN` holds the program's absolute path, `EXPECTED_VERSION` the version it must report.

mod steps;

use std::process::Output;

use cucumber::World;

/// What one scenario knows: the program under test and its last run.
#[derive(Debug, Default, World)]
pub(crate) struct E2eWorld {
    pub(crate) program: Option<String>,
    pub(crate) last_run: Option<Output>,
}

#[tokio::main]
async fn main() {
    E2eWorld::cucumber()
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
