//! Takes the connections of one script.

use std::sync::Arc;
use std::time::Duration;

use tokio::io::{self, AsyncWriteExt};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use tokio::task::JoinSet;

use crate::adapters::secondary::channel::vsock::call_request::read_call;
use crate::adapters::secondary::channel::vsock::call_response::line_of;
use crate::core::application::call_handler_service::CallHandlerService;
use crate::core::domain::function_call_value_object::{CallError, CallErrorKindEnum};

const MAX_AT_ONCE: usize = 16;
/// Further connections only hear a refusal; past this many they are cut without one, so that a
/// script cannot use up the files the program may open.
const MAX_REFUSED_AT_ONCE: usize = 32;
/// How long a refused script may take to read why.
const REFUSAL_TIME: Duration = Duration::from_secs(1);
const PAUSE_AFTER_ERROR: Duration = Duration::from_millis(10);

/// The calls of one script; they end with this value.
pub(crate) struct CallListener {
    handler: Arc<dyn CallHandlerService>,
    places: Arc<Semaphore>,
    refusals: Arc<Semaphore>,
    running: JoinSet<io::Result<()>>,
}

impl CallListener {
    pub(crate) fn new(handler: Arc<dyn CallHandlerService>) -> Self {
        Self {
            handler,
            places: Arc::new(Semaphore::new(MAX_AT_ONCE)),
            refusals: Arc::new(Semaphore::new(MAX_REFUSED_AT_ONCE)),
            running: JoinSet::new(),
        }
    }

    /// Takes connections until somebody ends the task.
    pub(crate) async fn listen(mut self, listener: UnixListener) {
        loop {
            self.forget_finished();
            if let Ok((stream, _)) = listener.accept().await {
                self.take(stream);
            } else {
                tokio::time::sleep(PAUSE_AFTER_ERROR).await;
            }
        }
    }

    fn forget_finished(&mut self) {
        while self.running.try_join_next().is_some() {}
    }

    fn take(&mut self, stream: UnixStream) {
        if let Ok(place) = Arc::clone(&self.places).try_acquire_owned() {
            let handler = Arc::clone(&self.handler);
            self.running.spawn(answer(stream, handler, place));
        } else if let Ok(place) = Arc::clone(&self.refusals).try_acquire_owned() {
            self.running.spawn(refuse(stream, place));
        }
    }
}

/// Reads the call, has it handled and writes the outcome.
async fn answer(
    mut stream: UnixStream,
    handler: Arc<dyn CallHandlerService>,
    _place: OwnedSemaphorePermit,
) -> io::Result<()> {
    let outcome = match read_call(&mut stream).await {
        Ok(call) => handler.handle(call).await,
        Err(error) => Err(error),
    };
    write(&mut stream, line_of(outcome)).await
}

async fn refuse(mut stream: UnixStream, _place: OwnedSemaphorePermit) -> io::Result<()> {
    write(&mut stream, line_of(Err(too_many()))).await?;
    let unread = async { io::copy(&mut stream, &mut io::sink()).await };
    let _ = tokio::time::timeout(REFUSAL_TIME, unread).await;
    Ok(())
}

async fn write(stream: &mut UnixStream, line: String) -> io::Result<()> {
    stream.write_all(line.as_bytes()).await?;
    stream.shutdown().await
}

fn too_many() -> CallError {
    CallError {
        kind: CallErrorKindEnum::LimitPassed,
        function: String::new(),
        message: format!("more than {MAX_AT_ONCE} calls at once; let some end first"),
    }
}

#[cfg(test)]
#[path = "call_listener_test.rs"]
mod call_listener_test;
