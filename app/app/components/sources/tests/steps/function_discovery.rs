use anyhow::{Context, ensure};
use cucumber::{given, then, when};

use crate::{
    SourcesWorld,
    support::{TestSources, source_entry, test_source},
};

#[given("two sources, one of which cannot start")]
fn one_source_cannot_start(world: &mut SourcesWorld) -> anyhow::Result<()> {
    let settings = [
        source_entry("github", &test_source()?, ""),
        source_entry("jira", "jira-mcp".as_ref(), ""),
    ];
    world.sources = Some(TestSources::new(&settings.concat(), &[])?);
    Ok(())
}

#[when("the agent searches for a function")]
async fn search(world: &mut SourcesWorld) -> anyhow::Result<()> {
    let sources = world.sources.as_ref().context("no source is set")?;
    world.list = Some(sources.gateway.list_functions().await?);
    Ok(())
}

#[then("the functions of the working source are found")]
fn working_source_is_found(world: &mut SourcesWorld) -> anyhow::Result<()> {
    let list = world.list.as_ref().context("nobody searched")?;
    ensure!(
        list.connected == ["github"],
        "connected: {:?}",
        list.connected
    );
    ensure!(
        list.functions
            .iter()
            .any(|function| function.id == "github.search_issues"),
        "the function is missing: {list:?}"
    );
    Ok(())
}

#[then("the answer names the source that is missing and why")]
fn missing_source_is_named(world: &mut SourcesWorld) -> anyhow::Result<()> {
    let list = world.list.as_ref().context("nobody searched")?;
    let missing: Vec<_> = list
        .unavailable
        .iter()
        .map(|source| (source.source.as_str(), source.reason.as_str()))
        .collect();
    ensure!(
        missing == [("jira", "command not found: jira-mcp")],
        "missing: {missing:?}"
    );
    Ok(())
}
