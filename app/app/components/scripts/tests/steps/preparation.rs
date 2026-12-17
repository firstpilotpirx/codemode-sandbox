use std::fs::File;
use std::sync::Arc;

use anyhow::{Context, ensure};
use cucumber::{given, then, when};
use scripts::{PrepareRuntimeUseCase, SetupCommand, SetupScreen, TerminalStyle};

use super::ScriptsWorld;
use crate::release::{ARCHIVE, Release};
use crate::support::FakeHost;

#[given("a Mac without the files the program needs")]
fn bare_mac(world: &mut ScriptsWorld) {
    world.host = Arc::new(FakeHost::default());
}

#[given("a server that delivers a changed file")]
async fn changed_file(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    let release = Release::published().await?;
    world.host = host_of(&release, "the hash of another file".to_owned())?;
    world.release = Some(release);
    Ok(())
}

#[given("everything is already there")]
async fn prepared_mac(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    let release = Release::published().await?;
    world.host = host_of(&release, release.sha256())?;
    prepare(world).await?;
    let (is_ready, text) = world.setup.take().context("nobody prepared")?;
    ensure!(is_ready, "{text}");
    ensure!(release.requests().await? == 1, "nothing was fetched");

    world.host = host_of(&release, release.sha256())?;
    world.release = Some(release);
    Ok(())
}

/// A Mac whose runtime comes from this release, known by this hash.
fn host_of(release: &Release, sha256: String) -> anyhow::Result<Arc<FakeHost>> {
    let mut host = FakeHost::that_is_ready();
    host.runtime = Some(Arc::new(release.client(sha256)?));
    Ok(Arc::new(host))
}

#[when("the user runs the preparation command")]
async fn prepare(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    let folder = tempfile::tempdir()?;
    let path = folder.path().join("output");
    let style = TerminalStyle {
        is_colored: false,
        is_live: false,
    };
    let screen = Arc::new(SetupScreen::new(Box::new(File::create(&path)?), style));
    let host = world.host.clone();
    let use_case = PrepareRuntimeUseCase::new(host.clone(), host, screen.clone());
    let command = SetupCommand::new(use_case, screen, "settings.toml".to_owned());
    let is_ready = command.execute().await;
    world.setup = Some((is_ready, std::fs::read_to_string(path)?));
    Ok(())
}

#[then("it ends well and a script can run")]
async fn script_can_run(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    let (is_ready, text) = world.setup.as_ref().context("nobody prepared")?;
    ensure!(*is_ready && text.contains("\nReady. Next:\n"), "{text}");
    world.connect("").await?;
    world.run_script().await?;
    world.success()?;
    Ok(())
}

#[then("it ends well and fetches nothing")]
async fn nothing_is_fetched(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    let (is_ready, text) = world.setup.as_ref().context("nobody prepared")?;
    ensure!(*is_ready && text.contains("nothing downloaded"), "{text}");
    let release = world.release.as_ref().context("no release")?;
    ensure!(release.requests().await? == 1, "it asked the server again");
    let events = world.host.events();
    ensure!(events.is_empty(), "{events:?}");
    Ok(())
}

#[then("it fails with a message that names the file")]
fn changed_file_is_named(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    let (is_ready, text) = world.setup.as_ref().context("nobody prepared")?;
    ensure!(!is_ready, "the preparation ended well");
    ensure!(
        text.contains(&format!("{ARCHIVE} is not the known file")),
        "{text}"
    );
    Ok(())
}

#[then("the file is not used")]
async fn file_is_not_used(world: &mut ScriptsWorld) -> anyhow::Result<()> {
    let release = world.release.as_ref().context("no release")?;
    let program = release.folder()?.runtime().join("bin/msb");
    ensure!(!program.exists(), "the program was unpacked");
    world.connect("").await?;
    world.run_script().await?;
    let texts = world.failure()?;
    let expected = "The files for running scripts are missing. \
                    Ask the user to run: codemode-sandbox setup";
    ensure!(texts == [expected], "{texts:?}");
    Ok(())
}
