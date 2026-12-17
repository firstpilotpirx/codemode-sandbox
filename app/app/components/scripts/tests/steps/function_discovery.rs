use anyhow::ensure;
use cucumber::{given, then, when};
use serde_json::json;

use super::ScriptsWorld;
use crate::sources_support::test_source;

const NAMES_IN_THE_FIRST_ANSWER: usize = 3;

#[given("a GitHub source with 40 functions")]
async fn source_with_many_functions(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    let program = test_source()?;
    let settings = format!(
        "[[sources]]\nname = \"github\"\ncommand = ['{}', 'many']\n",
        program.display()
    );
    world.start(&settings).await
}

#[given("a connected source")]
#[given("a source with a function whose parameter description refers to itself")]
async fn connected_source(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    world.start_with_source().await
}

#[when(expr = "the agent searches for {string}")]
async fn search(world: &mut ScriptsWorld, words: String) -> anyhow::Result<()> {
    world
        .ask("search_functions", json!({ "query": words }))
        .await
}

#[when("the agent asks for the description of two functions")]
async fn describe_two(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    describe(world, &["github.search_issues", "github.page"]).await
}

#[when("the agent asks for the description of a misspelled function")]
async fn describe_misspelled(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    describe(world, &["github.search_issue"]).await
}

#[when("the agent asks for its description")]
async fn describe_tree(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    describe(world, &["github.tree"]).await
}

async fn describe(world: &mut ScriptsWorld, names: &[&str]) -> anyhow::Result<()> {
    world
        .ask("describe_functions", json!({ "names": names }))
        .await
}

#[then("the function that searches issues is among the first three")]
fn search_function_is_near_the_top(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    let text = &world.success()?[0];
    ensure!(
        text.lines()
            .take(NAMES_IN_THE_FIRST_ANSWER)
            .any(|line| line.starts_with("github.search_issues ")),
        "{text}"
    );
    Ok(())
}

#[then("the answer holds names and one-line descriptions, no parameters")]
fn only_names_and_lines(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    let text = &world.success()?[0];
    ensure!(
        text.contains("   Search issues in repositories\n"),
        "{text}"
    );
    ensure!(
        text.lines().all(|line| line.starts_with("github.")),
        "{text}"
    );
    ensure!(!text.contains("per_page"), "{text}");
    Ok(())
}

#[then("the answer says that nothing matches and names the connected sources")]
fn nothing_matches(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    let texts = world.success()?;
    ensure!(
        texts == ["No function matches \"zebra\". Connected sources: github."],
        "{texts:?}"
    );
    Ok(())
}

#[then("the answer describes these two and no other function")]
fn two_descriptions(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    let texts = world.success()?;
    let expected = [
"sdk.github.search_issues(query: str, per_page: int = ..., order: Literal[\"asc\", \"desc\"] = ...) -> Any",
"  Search issues in repositories",
"  query     required  Search words",
"  per_page  optional  Results per page",
"  order     optional  Sort order",
"",
"sdk.github.page(**{\"page-size\": int}) -> Any",
"  Take a parameter Python cannot write",
"  page-size  optional",
"    pass it as **{\"page-size\": 5}",
].join("\n");
    ensure!(texts == [expected], "{texts:?}");
    Ok(())
}

#[then("the answer says it does not exist and offers the closest names")]
fn closest_names(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    let text = &world.success()?[0];
    ensure!(
        text.starts_with("github.search_issue does not exist. Closest names: github.search_issues"),
        "{text}"
    );
    Ok(())
}

#[then("the function is described, with the difficult part shown as any value")]
fn difficult_part_is_any(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    let text = &world.success()?[0];
    ensure!(
        text.starts_with("sdk.github.tree(node: dict[str, Any] = ..., paths: list[Any] = ...)"),
        "{text}"
    );
    ensure!(
        text.contains("as the source writes it: {"),
        "the original text is missing: {text}"
    );
    Ok(())
}

#[then("all other functions of the source stay usable")]
async fn others_are_usable(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    describe(world, &["github.echo"]).await?;
    let text = &world.success()?[0];
    ensure!(
        text.starts_with("sdk.github.echo(text: str = ...) -> Any"),
        "{text}"
    );
    Ok(())
}
