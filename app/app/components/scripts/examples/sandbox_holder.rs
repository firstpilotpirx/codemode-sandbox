//! A program with one sandbox and an open channel, for tests that kill it.
//!
//! Usage: `sandbox_holder <folder>`; prints the slot of its sandbox and waits.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use async_trait::async_trait;
use scripts::{
    CallError, CallHandlerService, ChannelService, FunctionCallValueObject, HomeFolder,
    MicrosandboxSandboxService, RuntimePinsRecord, SandboxService, SandboxSpecValueObject,
    VsockChannelService,
};

const TIME_LIMIT: Duration = Duration::from_secs(120);

struct NoFunctions;

#[async_trait]
impl CallHandlerService for NoFunctions {
    async fn handle(&self, _call: FunctionCallValueObject) -> Result<String, CallError> {
        Ok("null".to_owned())
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let root = std::env::args_os().nth(1).context("no folder")?;
    let pins = RuntimePinsRecord::built_in()?;
    let folder = HomeFolder::new(PathBuf::from(root), &pins.version)?;
    let sandboxes = MicrosandboxSandboxService::new(folder, pins.image)?;
    let channels = VsockChannelService::default();
    let spec = SandboxSpecValueObject {
        time_limit: TIME_LIMIT,
    };
    let sandbox = sandboxes.create(spec).await?;
    channels.open(&sandbox, Arc::new(NoFunctions)).await?;
    println!("{}", sandbox.slot);
    tokio::time::sleep(TIME_LIMIT).await;
    sandboxes.destroy(&sandbox).await;
    Ok(())
}
