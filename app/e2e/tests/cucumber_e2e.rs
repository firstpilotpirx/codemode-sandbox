//! Runs the scenarios of `tests/features/` on the built program, one after another.
//!
//! `SUT_BIN` holds the program's absolute path, `EXPECTED_VERSION` the version it must report and
//! `E2E_HOME` the folder of this run, which holds the test source.

mod steps;
mod support;

use std::fs;
use std::process::Output;
use std::time::Duration;

use anyhow::{Context, ensure};
use cucumber::World;

use support::{Agent, Answer, mac};

/// What one scenario knows.
#[derive(Debug, Default, World)]
pub(crate) struct E2eWorld {
    pub(crate) program: Option<String>,
    pub(crate) last_run: Option<Output>,
    /// Lines of the settings above the source.
    pub(crate) limits: String,
    pub(crate) script: String,
    pub(crate) agent: Option<Agent>,
    /// Programs of other agents.
    pub(crate) others: Vec<Agent>,
    /// The scripts that run, by the numbers of their requests.
    pub(crate) running: Vec<u64>,
    pub(crate) answers: Vec<Answer>,
    pub(crate) took: Duration,
    pub(crate) processes: Vec<u64>,
}

impl E2eWorld {
    /// Connects an agent on the prepared Mac, with the test source under the name `github`.
    pub(crate) async fn connect(&mut self, key: &str) -> anyhow::Result<()> {
        let preparation = mac::preparation().await?;
        ensure!(preparation.status.success(), "setup: {preparation:?}");
        let home = mac::shared_home()?;
        fs::write(home.join("settings.toml"), self.settings()?)?;
        self.agent = Some(Agent::connect(&home, key).await?);
        Ok(())
    }

    fn settings(&self) -> anyhow::Result<String> {
        Ok(format!(
            concat!(
                "{}[[sources]]\nname = \"github\"\ncommand = ['{}']\n",
                "env_from = {{ GITHUB_PERSONAL_ACCESS_TOKEN = \"{}\" }}\n"
            ),
            self.limits,
            mac::test_source()?.display(),
            support::KEY_VARIABLE
        ))
    }

    pub(crate) fn agent(&mut self) -> anyhow::Result<&mut Agent> {
        self.agent.as_mut().context("no agent is connected")
    }

    /// The text parts of the last answer, which must be a success.
    pub(crate) fn success(&self) -> anyhow::Result<&[String]> {
        self.texts(false)
    }

    /// The text parts of the last answer, which must be a failure.
    pub(crate) fn failure(&self) -> anyhow::Result<&[String]> {
        self.texts(true)
    }

    fn texts(&self, is_failure: bool) -> anyhow::Result<&[String]> {
        let answer = self.answers.last().context("the agent got no answer")?;
        ensure!(answer.is_failure == is_failure, "{answer:?}");
        Ok(&answer.texts)
    }

    /// Closes what a scenario opened, even when the scenario failed.
    async fn finish(world: Option<&mut Self>) {
        if let Some(world) = world {
            let outcome = world.close().await;
            assert!(outcome.is_ok(), "the scenario left something: {outcome:?}");
        }
    }

    /// Ends every program; none may leave a VM or a source.
    async fn close(&mut self) -> anyhow::Result<()> {
        for mut agent in self.agent.take().into_iter().chain(self.others.drain(..)) {
            agent.disconnect();
            agent.ended().await?;
        }
        let left = [mac::vms().await?, mac::sources().await?].concat();
        ensure!(left.is_empty(), "left running: {left:?}");
        Ok(())
    }
}

#[tokio::main]
async fn main() {
    E2eWorld::cucumber()
        .fail_on_skipped()
        .max_concurrent_scenarios(1)
        .after(|_, _, _, _, world| Box::pin(E2eWorld::finish(world)))
        .filter_run_and_exit("tests/features", |feature, _, scenario| {
            !feature
                .tags
                .iter()
                .chain(&scenario.tags)
                .any(|tag| tag == "wip")
        })
        .await;
}
