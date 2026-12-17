//! A program's view of a Mac without VMs: its sandbox does what a script would do.

use std::collections::BTreeMap;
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
use tokio::sync::Barrier;
use tokio_util::sync::CancellationToken;

use super::fake_mac::FakeMac;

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
    /// It leaves a file named as its code, waits for the other scripts that meet here and prints
    /// the names of the files it sees.
    pub(crate) meets: Option<Arc<Barrier>>,
    pub(crate) prints: String,
    /// It then runs until its sandbox is lost or [`FakeHost::finished`] is set.
    pub(crate) never_ends: bool,
}

/// The fake behind every port but the one to the functions.
#[derive(Default)]
pub(crate) struct FakeHost {
    pub(crate) mac: Arc<FakeMac>,
    pub(crate) script: Mutex<FakeScript>,
    pub(crate) is_ready: Mutex<bool>,
    /// Takes the place of the fake runtime.
    pub(crate) runtime: Option<Arc<dyn RuntimeService>>,
    /// Lets a script that never ends come to a good end.
    pub(crate) finished: CancellationToken,
    handlers: Mutex<BTreeMap<u32, Arc<dyn CallHandlerService>>>,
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

    async fn play(&self, slot: u32, code: &str, result: &mut ScriptResultValueObject) {
        let script = locked(&self.script).clone();
        if !self.make_calls(slot, &script, result).await {
            return;
        }
        if let Some(meeting) = &script.meets {
            self.mac.write_file(slot, code);
            meeting.wait().await;
            let seen = self.mac.files(slot).join("\n");
            result.printed.push(seen.as_bytes());
        }
        result.printed.push(script.prints.as_bytes());
        if script.never_ends {
            result.ending = self.wait_for_an_end(slot).await;
        }
    }

    /// Whether the script goes on after its calls.
    async fn make_calls(
        &self,
        slot: u32,
        script: &FakeScript,
        result: &mut ScriptResultValueObject,
    ) -> bool {
        let handler = locked(&self.handlers).get(&slot).cloned();
        let Some(handler) = handler else {
            result.ending = ScriptEndingEnum::SandboxLost;
            return false;
        };
        for (function, arguments) in &script.calls {
            let call = FunctionCallValueObject {
                function: (*function).to_owned(),
                arguments: (*arguments).to_owned(),
            };
            match handler.handle(call).await {
                Ok(answer) => result.printed.push(format!("{answer}\n").as_bytes()),
                Err(_) if script.catches_errors => {}
                Err(error) => {
                    let text = format!("ToolError: {error}\n");
                    result.error_tail.push(text.as_bytes());
                    result.ending = ScriptEndingEnum::Ended { exit_code: 1 };
                    return false;
                }
            }
        }
        true
    }

    async fn wait_for_an_end(&self, slot: u32) -> ScriptEndingEnum {
        let lost = self.mac.lost(slot);
        tokio::select! {
            () = self.finished.cancelled() => ScriptEndingEnum::Ended { exit_code: 0 },
            () = lost.cancelled() => ScriptEndingEnum::SandboxLost,
            () = self.closed.cancelled() => ScriptEndingEnum::SandboxLost,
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
        let slot = self.mac.add();
        Ok(SandboxValueObject {
            slot,
            socket_path: format!("run/{slot}/s"),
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
        sandbox: &SandboxValueObject,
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
            self.play(sandbox.slot, &script.code, &mut result).await;
        }
        Ok(result)
    }

    async fn destroy(&self, sandbox: &SandboxValueObject) {
        self.note("destroy");
        self.mac.remove(sandbox.slot);
    }

    async fn remove_left_over(&self) -> Result<(), SandboxError> {
        self.note("remove left over");
        self.mac.remove_abandoned();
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
        sandbox: &SandboxValueObject,
        handler: Arc<dyn CallHandlerService>,
    ) -> Result<(), ChannelError> {
        locked(&self.handlers).insert(sandbox.slot, handler);
        Ok(())
    }

    async fn close(&self, sandbox: &SandboxValueObject) {
        locked(&self.handlers).remove(&sandbox.slot);
    }
}

#[async_trait]
impl RuntimeService for FakeHost {
    async fn is_ready(&self) -> bool {
        match &self.runtime {
            Some(runtime) => runtime.is_ready().await,
            None => *locked(&self.is_ready),
        }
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
        if let Some(runtime) = &self.runtime {
            return runtime.install(progress).await;
        }
        progress.fetched(PreparationStepEnum::VmRuntime, MIB, Some(2 * MIB));
        Ok(())
    }

    async fn mark_ready(&self) -> Result<(), RuntimeFilesError> {
        if let Some(runtime) = &self.runtime {
            return runtime.mark_ready().await;
        }
        *locked(&self.is_ready) = true;
        Ok(())
    }
}

impl ClockService for FakeHost {
    fn now(&self) -> Duration {
        Duration::ZERO
    }
}
