use std::sync::Arc;

use anyhow::Context;
use cucumber::World;
use scripts::FunctionsGatewayClient;
use serde_json::{Value, json};

use crate::sources_support::{TestSources, source_entry, test_source};
use crate::support::{FakeHost, FakeScript, TestAgent, ToolAnswer, locked};

/// What one scenario knows.
#[derive(Debug, Default, World)]
pub(crate) struct ScriptsWorld {
    sources: Option<TestSources>,
    pub(crate) host: Arc<FakeHost>,
    agent: Option<TestAgent>,
    answer: Option<ToolAnswer>,
    /// Whether `setup` ended well, and what it wrote.
    pub(crate) setup: Option<(bool, String)>,
}

impl ScriptsWorld {
    /// A Mac that is ready, an agent and these settings.
    pub(crate) async fn start(&mut self, settings: &str) -> anyhow::Result<()> {
        self.host = Arc::new(FakeHost::that_is_ready());
        self.connect(settings).await
    }

    /// As [`Self::start`], with the test source under the name `github`.
    pub(crate) async fn start_with_source(&mut self) -> anyhow::Result<()> {
        self.start(&source_entry("github", &test_source()?, ""))
            .await
    }

    /// Connects an agent to the Mac as it is.
    pub(crate) async fn connect(&mut self, settings: &str) -> anyhow::Result<()> {
        let sources = TestSources::new(settings, &[])?;
        let functions = Arc::new(FunctionsGatewayClient::new(sources.gateway.clone()));
        self.agent = Some(TestAgent::connect(functions, self.host.clone()).await?);
        self.sources = Some(sources);
        Ok(())
    }

    /// Ends the agent's server and the sources; the program must be able to end after each scenario.
    pub(crate) async fn close(&mut self) -> anyhow::Result<()> {
        if let Some(agent) = self.agent.take() {
            agent.close().await?;
        }
        if let Some(sources) = self.sources.take() {
            sources.gateway.close().await;
        }
        Ok(())
    }

    pub(crate) fn write_settings(&self, settings: &str) -> anyhow::Result<()> {
        let sources = self.sources.as_ref().context("no settings are set")?;
        sources.write_settings(settings)
    }

    /// Sets what the next script does.
    pub(crate) fn set_script(&self, script: FakeScript) {
        *locked(&self.host.script) = script;
    }

    pub(crate) async fn ask(&mut self, tool: &'static str, arguments: Value) -> anyhow::Result<()> {
        let agent = self.agent.as_ref().context("no agent is connected")?;
        self.answer = Some(agent.call(tool, arguments).await?);
        Ok(())
    }

    pub(crate) async fn run_script(&mut self) -> anyhow::Result<()> {
        let arguments = json!({ "language": "python", "code": "pass" });
        self.ask("run_script", arguments).await
    }

    /// The text parts of the last answer, which must be a success.
    pub(crate) fn success(&self) -> anyhow::Result<&[String]> {
        self.texts(false).context("the agent got a failure")
    }

    /// The text parts of the last answer, which must be a failure.
    pub(crate) fn failure(&self) -> anyhow::Result<&[String]> {
        self.texts(true).context("the agent got a success")
    }

    fn texts(&self, is_failure: bool) -> Option<&[String]> {
        self.answer
            .as_ref()
            .filter(|answer| answer.is_failure == is_failure)
            .map(|answer| answer.texts.as_slice())
    }
}
