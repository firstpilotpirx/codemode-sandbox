//! A Mac without VMs: its sandbox does what a script would do.

use std::fmt::{self, Debug, Formatter};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use async_trait::async_trait;
use scripts::{
    CallHandlerService, ChannelError, ChannelService, ClockService, ErrorTailValueObject,
    FunctionCallValueObject, PreparationProgressService, PreparationStepEnum,
    PrintedOutputValueObject, RuntimeFilesError, RuntimeService, RuntimeVersionsValueObject,
    SandboxError, SandboxService, SandboxSpecValueObject, SandboxValueObject, ScriptEndingEnum,
    ScriptResultValueObject, ScriptValueObject,
};
use tokio_util::sync::CancellationToken;

const MIB: u64 = 1024 * 1024;

/// The value behind a lock, also after a test failed while it held the lock.
pub(crate) fn locked<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
    value.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the script in the sandbox does, in this order.
#[derive(Debug, Clone, Default)]
pub(crate) struct FakeScript {
    /// The functions it calls, with the arguments as JSON text. It prints each answer.
    pub(crate) calls: Vec<(&'static str, &'static str)>,
    pub(crate) catches_errors: bool,
    pub(crate) prints: String,
    /// It then runs until its sandbox is lost.
    pub(crate) never_ends: bool,
}

/// The fake behind every port but the one to the functions.
#[derive(Default)]
pub(crate) struct FakeHost {
    pub(crate) script: Mutex<FakeScript>,
    pub(crate) is_ready: Mutex<bool>,
    /// What the server delivers in place of the known file.
    pub(crate) changed_file: Mutex<Option<RuntimeFilesError>>,
    handler: Mutex<Option<Arc<dyn CallHandlerService>>>,
    events: Mutex<Vec<&'static str>>,
    closed: CancellationToken,
}

impl FakeHost {
    pub(crate) fn that_is_ready() -> Self {
        Self {
            is_ready: Mutex::new(true),
            ..Self::default()
        }
    }

    pub(crate) fn events(&self) -> Vec<&'static str> {
        locked(&self.events).clone()
    }

    fn note(&self, event: &'static str) {
        locked(&self.events).push(event);
    }

    async fn play(&self, script: FakeScript, result: &mut ScriptResultValueObject) {
        let handler = locked(&self.handler).clone();
        let Some(handler) = handler else {
            result.ending = ScriptEndingEnum::SandboxLost;
            return;
        };
        for (function, arguments) in script.calls {
            let call = FunctionCallValueObject {
                function: function.to_owned(),
                arguments: arguments.to_owned(),
            };
            match handler.handle(call).await {
                Ok(answer) => result.printed.push(format!("{answer}\n").as_bytes()),
                Err(_) if script.catches_errors => {}
                Err(error) => {
                    let text = format!("ToolError: {error}\n");
                    result.error_tail.push(text.as_bytes());
                    result.ending = ScriptEndingEnum::Ended { exit_code: 1 };
                    return;
                }
            }
        }
        result.printed.push(script.prints.as_bytes());
        if script.never_ends {
            self.closed.cancelled().await;
            result.ending = ScriptEndingEnum::SandboxLost;
        }
    }
}

impl Debug for FakeHost {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("FakeHost").finish_non_exhaustive()
    }
}

#[async_trait]
impl SandboxService for FakeHost {
    async fn create(
        &self,
        _spec: SandboxSpecValueObject,
    ) -> Result<SandboxValueObject, SandboxError> {
        self.note("create");
        Ok(SandboxValueObject {
            slot: 1,
            socket_path: "run/1/s".to_owned(),
        })
    }

    async fn create_with_fetch(
        &self,
        spec: SandboxSpecValueObject,
        progress: &dyn PreparationProgressService,
    ) -> Result<SandboxValueObject, SandboxError> {
        progress.fetched(PreparationStepEnum::PythonImage, MIB, None);
        self.create(spec).await
    }

    async fn run(
        &self,
        _sandbox: &SandboxValueObject,
        script: &ScriptValueObject,
    ) -> Result<ScriptResultValueObject, SandboxError> {
        self.note("run");
        let mut result = ScriptResultValueObject {
            ending: ScriptEndingEnum::Ended { exit_code: 0 },
            printed: PrintedOutputValueObject::new(script.result_bytes),
            error_tail: ErrorTailValueObject::default(),
        };
        let is_test_script = script == &ScriptValueObject::test_script();
        if !is_test_script {
            let script = locked(&self.script).clone();
            self.play(script, &mut result).await;
        }
        Ok(result)
    }

    async fn destroy(&self, _sandbox: &SandboxValueObject) {
        self.note("destroy");
    }

    async fn remove_left_over(&self) -> Result<(), SandboxError> {
        self.note("remove left over");
        Ok(())
    }

    async fn close(&self) {
        self.note("close sandboxes");
        self.closed.cancel();
    }
}

#[async_trait]
impl ChannelService for FakeHost {
    async fn open(
        &self,
        _sandbox: &SandboxValueObject,
        handler: Arc<dyn CallHandlerService>,
    ) -> Result<(), ChannelError> {
        *locked(&self.handler) = Some(handler);
        Ok(())
    }

    async fn close(&self, _sandbox: &SandboxValueObject) {
        *locked(&self.handler) = None;
    }
}

#[async_trait]
impl RuntimeService for FakeHost {
    async fn is_ready(&self) -> bool {
        *locked(&self.is_ready)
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
        self.note("download");
        progress.fetched(PreparationStepEnum::VmRuntime, MIB, Some(2 * MIB));
        locked(&self.changed_file).clone().map_or(Ok(()), Err)
    }

    async fn mark_ready(&self) -> Result<(), RuntimeFilesError> {
        *locked(&self.is_ready) = true;
        Ok(())
    }
}

impl ClockService for FakeHost {
    fn now(&self) -> Duration {
        Duration::ZERO
    }
}
