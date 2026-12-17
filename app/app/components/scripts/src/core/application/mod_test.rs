//! One fake behind every port; it writes down what it is asked.

use std::pin::pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use async_trait::async_trait;

use super::call_handler_service::CallHandlerService;
use super::channel_service::ChannelService;
use super::clock_service::ClockService;
use super::functions_service::FunctionsService;
use super::port_errors::{ChannelError, RuntimeFilesError, SandboxError, SettingsError};
use super::preparation_progress_service::PreparationProgressService;
use super::runtime_service::RuntimeService;
use super::sandbox_service::SandboxService;
use super::script_value_object::ScriptValueObject;
use crate::core::domain::function_call_value_object::{CallError, FunctionCallValueObject};
use crate::core::domain::function_catalog_value_object::FunctionCatalogValueObject;
use crate::core::domain::limits_value_object::LimitsValueObject;
use crate::core::domain::preparation_step_enum::{PreparationStepEnum, RuntimeVersionsValueObject};
use crate::core::domain::sandbox_value_object::{SandboxSpecValueObject, SandboxValueObject};
use crate::core::domain::script_result_value_object::{ScriptEndingEnum, ScriptResultValueObject};
use crate::core::mod_test::ended_with;

const TIME_LIMIT: Duration = Duration::from_secs(120);
const MAX_TIME_LIMIT: Duration = Duration::from_mins(10);
const RESULT_BYTES: usize = 64;

/// What the fake answers, and what it was asked.
pub(crate) struct FakeHost {
    pub(crate) catalog: Result<FunctionCatalogValueObject, SettingsError>,
    pub(crate) is_ready: bool,
    pub(crate) install: Result<(), RuntimeFilesError>,
    pub(crate) create: Result<(), SandboxError>,
    pub(crate) open: Result<(), ChannelError>,
    pub(crate) run: Result<ScriptEndingEnum, SandboxError>,
    pub(crate) now: Mutex<Duration>,
    pub(crate) handler: Mutex<Option<Arc<dyn CallHandlerService>>>,
    pub(crate) events: Mutex<Vec<String>>,
}

impl Default for FakeHost {
    fn default() -> Self {
        Self {
            catalog: Ok(FunctionCatalogValueObject::default()),
            is_ready: true,
            install: Ok(()),
            create: Ok(()),
            open: Ok(()),
            run: Ok(ScriptEndingEnum::Ended { exit_code: 0 }),
            now: Mutex::default(),
            handler: Mutex::default(),
            events: Mutex::default(),
        }
    }
}

impl FakeHost {
    pub(crate) fn events(&self) -> Vec<String> {
        self.events.lock().unwrap().clone()
    }

    pub(crate) fn pass_time(&self, time: Duration) {
        *self.now.lock().unwrap() += time;
    }

    fn note(&self, event: impl Into<String>) {
        self.events.lock().unwrap().push(event.into());
    }
}

/// The call a script of these tests makes.
pub(crate) fn call() -> FunctionCallValueObject {
    FunctionCallValueObject {
        function: "github.list_issues".to_owned(),
        arguments: "{}".to_owned(),
    }
}

/// The outcome of work that never has to wait, as all work on the fake.
pub(crate) fn run_now<T>(work: impl Future<Output = T>) -> T {
    match pin!(work).poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(outcome) => outcome,
        Poll::Pending => panic!("the fake never waits"),
    }
}

#[async_trait]
impl FunctionsService for FakeHost {
    async fn read_limits(&self) -> Result<LimitsValueObject, SettingsError> {
        self.catalog.clone().map(|_| LimitsValueObject {
            time_limit: TIME_LIMIT,
            max_time_limit: MAX_TIME_LIMIT,
            result_bytes: RESULT_BYTES,
        })
    }

    async fn list(&self) -> Result<FunctionCatalogValueObject, SettingsError> {
        self.catalog.clone()
    }

    async fn call(
        &self,
        call: &FunctionCallValueObject,
        time_left: Duration,
    ) -> Result<String, CallError> {
        let left = time_left.as_millis();
        self.note(format!(
            "call {} {} with {left}ms left",
            call.function, call.arguments
        ));
        Ok("[]".to_owned())
    }
}

#[async_trait]
impl SandboxService for FakeHost {
    async fn create(
        &self,
        spec: SandboxSpecValueObject,
    ) -> Result<SandboxValueObject, SandboxError> {
        self.note(format!("create for {}s", spec.time_limit.as_secs()));
        self.create.clone().map(|()| SandboxValueObject {
            slot: 1,
            socket_path: "run/1/s".to_owned(),
        })
    }

    async fn create_with_fetch(
        &self,
        spec: SandboxSpecValueObject,
        progress: &dyn PreparationProgressService,
    ) -> Result<SandboxValueObject, SandboxError> {
        progress.fetched(PreparationStepEnum::PythonImage, 1, None);
        self.create(spec).await
    }

    async fn run(
        &self,
        _sandbox: &SandboxValueObject,
        script: &ScriptValueObject,
    ) -> Result<ScriptResultValueObject, SandboxError> {
        self.note(format!("run {}", script.code));
        let handler = self.handler.lock().unwrap().clone();
        if let Some(handler) = handler {
            handler.handle(call()).await.unwrap();
        }
        self.run.clone().map(ended_with)
    }

    async fn destroy(&self, sandbox: &SandboxValueObject) {
        self.note(format!("destroy {}", sandbox.slot));
    }

    async fn remove_left_over(&self) -> Result<(), SandboxError> {
        self.note("remove left over");
        self.create.clone()
    }

    async fn close(&self) {
        self.note("close sandboxes");
    }
}

#[async_trait]
impl ChannelService for FakeHost {
    async fn open(
        &self,
        sandbox: &SandboxValueObject,
        handler: Arc<dyn CallHandlerService>,
    ) -> Result<(), ChannelError> {
        self.note(format!("open {}", sandbox.socket_path));
        *self.handler.lock().unwrap() = Some(handler);
        self.open.clone()
    }

    async fn close(&self, sandbox: &SandboxValueObject) {
        self.note(format!("close {}", sandbox.socket_path));
    }
}

#[async_trait]
impl RuntimeService for FakeHost {
    async fn is_ready(&self) -> bool {
        self.is_ready
    }

    fn versions(&self) -> RuntimeVersionsValueObject {
        RuntimeVersionsValueObject {
            runtime: "microsandbox 0.8.5".to_owned(),
            image: "Python 3.14.11".to_owned(),
        }
    }

    async fn install(
        &self,
        progress: &dyn PreparationProgressService,
    ) -> Result<(), RuntimeFilesError> {
        progress.fetched(PreparationStepEnum::VmRuntime, 1, Some(2));
        self.install.clone()
    }

    async fn mark_ready(&self) -> Result<(), RuntimeFilesError> {
        self.note("mark ready");
        Ok(())
    }
}

impl PreparationProgressService for FakeHost {
    fn started(&self, step: PreparationStepEnum) {
        self.note(format!("{step:?} started"));
    }

    fn fetched(&self, step: PreparationStepEnum, bytes: u64, total: Option<u64>) {
        self.note(format!("{step:?} fetched {bytes} of {total:?}"));
    }

    fn succeeded(&self, step: PreparationStepEnum, version: Option<&str>) {
        self.note(format!("{step:?} succeeded: {version:?}"));
    }

    fn failed(&self, step: PreparationStepEnum) {
        self.note(format!("{step:?} failed"));
    }
}

impl ClockService for FakeHost {
    fn now(&self) -> Duration {
        *self.now.lock().unwrap()
    }
}
