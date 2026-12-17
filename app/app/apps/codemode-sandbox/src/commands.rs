//! The commands `setup` and `serve`: wiring only. Each says whether it ended well.

use std::io::{self, IsTerminal};

use scripts::{AgentServer, ScriptsConfig, ScriptsConfigError, TerminalStyle};
use sources::{SourcesConfig, SourcesGateway};

use crate::end_signal::end_signal;
use crate::environment::Environment;

/// Prepares this Mac to run scripts.
pub(crate) async fn setup(environment: &Environment) -> anyhow::Result<bool> {
    let output = io::stdout();
    let style = TerminalStyle::of(output.is_terminal(), &environment.variables);
    let setup = scripts_config(environment)?.setup_command(Box::new(output), style)?;
    Ok(setup.execute().await)
}

/// Serves one agent on standard input and output until either side ends it. The sources end last:
/// a script may call them until its sandbox is gone.
pub(crate) async fn serve(environment: &Environment) -> anyhow::Result<bool> {
    let sources = sources_of(environment)?;
    let outcome = serve_with(&sources, environment).await;
    sources.close().await;
    outcome?;
    Ok(true)
}

/// A mistake in the settings stops the program before it answers anything.
async fn serve_with(sources: &SourcesGateway, environment: &Environment) -> anyhow::Result<()> {
    sources.read_limits().await?;
    let server = scripts_config(environment)?.agent_server(sources.clone());
    talk(server).await
}

async fn talk(server: Result<AgentServer, ScriptsConfigError>) -> anyhow::Result<()> {
    let asked_to_end = end_signal()?;
    let (input, output) = (tokio::io::stdin(), tokio::io::stdout());
    let outcome = server?.serve(input, output, asked_to_end).await;
    outcome.map_err(anyhow::Error::from)
}

fn sources_of(environment: &Environment) -> anyhow::Result<SourcesGateway> {
    let config = SourcesConfig {
        settings_path: environment.folder()?.settings(),
        environment: environment.variables.clone(),
    };
    Ok(config.build())
}

fn scripts_config(environment: &Environment) -> anyhow::Result<ScriptsConfig> {
    let folder = environment.folder()?;
    Ok(ScriptsConfig {
        settings_path: folder.shown_settings(),
        home: folder.path,
    })
}

/// The text of an error, with the settings file painted as a path.
pub(crate) fn error_text(error: &anyhow::Error, environment: &Environment) -> String {
    let style = TerminalStyle::of(io::stderr().is_terminal(), &environment.variables);
    let text = painted(&error.to_string(), &shown_settings(environment), style);
    format!("{} {text}\n", style.bad("error:"))
}

fn shown_settings(environment: &Environment) -> String {
    let folder = environment.folder();
    folder
        .map(|folder| folder.shown_settings())
        .unwrap_or_default()
}

fn painted(text: &str, settings: &str, style: TerminalStyle) -> String {
    text.strip_prefix(settings).map_or_else(
        || text.to_owned(),
        |rest| format!("{}{rest}", style.path(settings)),
    )
}

#[cfg(test)]
#[path = "commands_test.rs"]
mod commands_test;
