use std::sync::Arc;
use std::time::Duration;

use anyhow::Context;
use cucumber::World;
use rmcp::model::CallToolRequestParams;
use scripts::FunctionsGatewayClient;
use serde_json::{Value, from_value, json};
use tokio::task::JoinHandle;
use tokio::time::{sleep, timeout};

use crate::release::Release;
use crate::sources_support::{TestSources, source_entry, test_source};
use crate::support::{FakeHost, FakeScript, TestAgent, ToolAnswer, locked};

const SOON: Duration = Duration::from_secs(4);
const A_MOMENT: Duration = Duration::from_millis(20);

/// A program with its agent and its settings.
#[derive(Debug)]
struct Program {
    agent: TestAgent,
    sources: TestSources,
}

/// What one scenario knows.
#[derive(Debug, Default, World)]
pub(crate) struct ScriptsWorld {
    /// The last one is the one the steps speak of.
    programs: Vec<Program>,
    pub(crate) host: Arc<FakeHost>,
    /// The view of a program that started before.
    pub(crate) other_host: Option<Arc<FakeHost>>,
    pub(crate) release: Option<Release>,
    running: Vec<JoinHandle<anyhow::Result<ToolAnswer>>>,
    pub(crate) answers: Vec<ToolAnswer>,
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
        let agent = TestAgent::connect(functions, self.host.clone()).await?;
        self.programs.push(Program { agent, sources });
        Ok(())
    }

    /// Ends every program; each must be able to end after each scenario.
    pub(crate) async fn close(&mut self) -> anyhow::Result<()> {
        for program in self.programs.drain(..) {
            program.agent.close().await?;
            program.sources.gateway.close().await;
        }
        Ok(())
    }

    fn program(&self) -> anyhow::Result<&Program> {
        self.programs.last().context("no agent is connected")
    }

    pub(crate) fn write_settings(&self, settings: &str) -> anyhow::Result<()> {
        self.program()?.sources.write_settings(settings)
    }

    /// Sets what the next script does.
    pub(crate) fn set_script(&self, script: FakeScript) {
        *locked(&self.host.script) = script;
    }

    pub(crate) async fn ask(&mut self, tool: &'static str, arguments: Value) -> anyhow::Result<()> {
        let answer = self.program()?.agent.call(tool, arguments).await?;
        self.answers.push(answer);
        Ok(())
    }

    pub(crate) async fn run_script(&mut self) -> anyhow::Result<()> {
        let arguments = json!({ "language": "python", "code": "pass" });
        self.ask("run_script", arguments).await
    }

    /// Sends a script and waits only until it runs.
    pub(crate) async fn begin_script(&mut self, code: &str) -> anyhow::Result<()> {
        let count = self.started_scripts() + 1;
        let arguments = json!({ "language": "python", "code": code });
        let request =
            CallToolRequestParams::new("run_script").with_arguments(from_value(arguments)?);
        let peer = self.program()?.agent.client.peer().clone();
        let answer = async move { ToolAnswer::of(&peer.call_tool(request).await?) };
        self.running.push(tokio::spawn(answer));
        let started = async {
            while self.started_scripts() < count {
                sleep(A_MOMENT).await;
            }
        };
        timeout(SOON, started).await.context("it never started")
    }

    fn started_scripts(&self) -> usize {
        let events = self.host.events();
        events.iter().filter(|event| **event == "run").count()
    }

    /// Takes the answers of the scripts sent by [`Self::begin_script`], in their order.
    pub(crate) async fn wait_for_scripts(&mut self) -> anyhow::Result<()> {
        for running in self.running.drain(..) {
            self.answers.push(timeout(SOON, running).await???);
        }
        Ok(())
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
        self.answers
            .last()
            .filter(|answer| answer.is_failure == is_failure)
            .map(|answer| answer.texts.as_slice())
    }
}
