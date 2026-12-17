use anyhow::ensure;
use cucumber::{given, then, when};

use super::ScriptsWorld;

#[given("a running program")]
async fn running_program(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    world.start("").await
}

#[when("the user makes a mistake in the settings and the agent runs a script")]
async fn mistake_and_script(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    world.write_settings("[limits]\ntimeout_secs = 5\n")?;
    world.run_script().await
}

#[then("the agent gets a failure that names the file, the line and the problem")]
fn failure_names_the_mistake(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    let text = &world.failure()?[0];
    ensure!(
        text.contains("settings.toml, line 2: unknown entry `timeout_secs`"),
        "{text}"
    );
    Ok(())
}

#[then("after the mistake is corrected the next script runs")]
async fn next_script_runs(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    world.write_settings("[limits]\ntimeout_seconds = 5\n")?;
    world.run_script().await?;
    world.success()?;
    Ok(())
}
