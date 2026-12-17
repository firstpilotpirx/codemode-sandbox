//! Runs the slice and component scenarios of `tests/features/`.

use cucumber::World;

/// What one scenario knows.
#[derive(Debug, Default, World)]
struct ScriptsWorld;

#[tokio::main]
async fn main() {
    ScriptsWorld::cucumber()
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
