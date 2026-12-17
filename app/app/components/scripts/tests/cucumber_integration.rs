//! Runs the slice and component scenarios of `tests/features/`.

mod release;
#[path = "../../sources/tests/support/mod.rs"]
mod sources_support;
mod steps;
mod support;

use cucumber::World;

use steps::ScriptsWorld;

#[tokio::main]
async fn main() {
    ScriptsWorld::cucumber()
        .fail_on_skipped()
        .after(|_, _, _, _, world| Box::pin(close(world)))
        .filter_run_and_exit("tests/features", |feature, _, scenario| {
            !feature
                .tags
                .iter()
                .chain(&scenario.tags)
                .any(|tag| tag == "wip")
        })
        .await;
}

async fn close(world: Option<&mut ScriptsWorld>) {
    if let Some(world) = world {
        let outcome = world.close().await;
        assert!(outcome.is_ok(), "the program did not end: {outcome:?}");
    }
}
