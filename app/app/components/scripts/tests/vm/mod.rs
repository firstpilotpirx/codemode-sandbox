//! A Mac made ready once for all tests with a real VM, by the program's own adapters.

#[path = "../../../sources/tests/support/built_example.rs"]
mod built_example;
mod python_sdk;
mod sandbox_slots;

use std::fs::{self, File, TryLockError};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Context, Result};
use async_trait::async_trait;
use scripts::{
    CallError, CallHandlerService, ChannelService, FunctionCallValueObject, HomeFolder,
    HttpRuntimeClient, MicrosandboxSandboxService, PreparationProgressService, PreparationStepEnum,
    PrepareRuntimeUseCase, RuntimePinsRecord, SandboxService, SandboxSpecValueObject,
    SandboxValueObject, ScriptResultValueObject, ScriptValueObject, VsockChannelService,
};

/// Short, since a socket path has at most 104 bytes; kept from one test run to the next.
const FOLDER: &str = "/tmp/cms-it";
const TIME_LIMIT: Duration = Duration::from_secs(60);
const RESULT_BYTES: usize = 65536;

/// The prepared Mac; one test at a time has it.
pub(crate) struct PreparedMac {
    pub(crate) folder: HomeFolder,
    pub(crate) pins: RuntimePinsRecord,
    pub(crate) sandboxes: Arc<MicrosandboxSandboxService>,
    _lock: File,
}

/// Nobody watches this preparation.
pub(crate) struct Silent;

impl PreparationProgressService for Silent {
    fn started(&self, _step: PreparationStepEnum) {}
    fn fetched(&self, _step: PreparationStepEnum, _bytes: u64, _total: Option<u64>) {}
    fn succeeded(&self, _step: PreparationStepEnum, _version: Option<&str>) {}
    fn failed(&self, _step: PreparationStepEnum) {}
}

impl PreparedMac {
    pub(crate) async fn take() -> Result<Self> {
        fs::create_dir_all(FOLDER)?;
        let lock = File::create(PathBuf::from(FOLDER).join("tests.lock"))?;
        while let Err(TryLockError::WouldBlock) = lock.try_lock() {
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        let pins = RuntimePinsRecord::built_in()?;
        let folder = HomeFolder::new(PathBuf::from(FOLDER), &pins.version)?;
        let sandboxes = Arc::new(service(&folder, &pins)?);
        PrepareRuntimeUseCase::new(
            Arc::new(HttpRuntimeClient::new(folder.clone(), pins.clone())),
            Arc::<MicrosandboxSandboxService>::clone(&sandboxes),
            Arc::new(Silent),
        )
        .execute()
        .await?;
        sandboxes.remove_left_over().await?;
        Ok(Self {
            folder,
            pins,
            sandboxes,
            _lock: lock,
        })
    }

    /// What another program on this Mac would use.
    pub(crate) fn another_program(&self) -> Result<MicrosandboxSandboxService> {
        service(&self.folder, &self.pins)
    }

    pub(crate) async fn create(&self) -> Result<SandboxValueObject> {
        self.sandboxes
            .create(spec())
            .await
            .context("create a sandbox")
    }

    /// Runs `code` in a sandbox of its own, without a channel.
    pub(crate) async fn run(&self, code: &str) -> Result<ScriptResultValueObject> {
        let sandbox = self.create().await?;
        let result = self.sandboxes.run(&sandbox, &script(code)).await;
        self.sandboxes.destroy(&sandbox).await;
        Ok(result?)
    }

    /// Runs `code` in a sandbox whose calls `handler` answers.
    pub(crate) async fn run_with_calls(
        &self,
        code: &str,
        handler: Arc<dyn CallHandlerService>,
    ) -> Result<ScriptResultValueObject> {
        let channels = VsockChannelService::default();
        let sandbox = self.create().await?;
        channels.open(&sandbox, handler).await?;
        let result = self.sandboxes.run(&sandbox, &script(code)).await;
        channels.close(&sandbox).await;
        self.sandboxes.destroy(&sandbox).await;
        Ok(result?)
    }
}

fn service(folder: &HomeFolder, pins: &RuntimePinsRecord) -> Result<MicrosandboxSandboxService> {
    Ok(MicrosandboxSandboxService::new(
        folder.clone(),
        pins.image.clone(),
    )?)
}

pub(crate) const fn spec() -> SandboxSpecValueObject {
    SandboxSpecValueObject {
        time_limit: TIME_LIMIT,
    }
}

pub(crate) fn script(code: &str) -> ScriptValueObject {
    ScriptValueObject {
        code: code.to_owned(),
        time_limit: TIME_LIMIT,
        result_bytes: RESULT_BYTES,
    }
}

/// Answers every call by one rule.
pub(crate) struct Answers(pub(crate) fn(FunctionCallValueObject) -> Result<String, CallError>);

#[async_trait]
impl CallHandlerService for Answers {
    async fn handle(&self, call: FunctionCallValueObject) -> Result<String, CallError> {
        (self.0)(call)
    }
}
