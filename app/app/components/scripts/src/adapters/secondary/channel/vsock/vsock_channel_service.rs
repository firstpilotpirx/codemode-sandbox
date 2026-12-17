//! The port to the way out of a sandbox, over Unix sockets.

use std::collections::HashMap;
use std::fs;
use std::io;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use async_trait::async_trait;
use tokio::net::UnixListener;
use tokio::task::JoinHandle;

use crate::adapters::secondary::channel::vsock::call_listener::CallListener;
use crate::core::application::call_handler_service::CallHandlerService;
use crate::core::application::channel_service::ChannelService;
use crate::core::application::port_errors::ChannelError;
use crate::core::domain::sandbox_value_object::SandboxValueObject;

/// One socket per sandbox, one connection per call.
#[derive(Debug, Default)]
pub struct VsockChannelService {
    listening: Mutex<HashMap<u32, JoinHandle<()>>>,
}

impl VsockChannelService {
    fn listening(&self) -> MutexGuard<'_, HashMap<u32, JoinHandle<()>>> {
        self.listening
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

#[async_trait]
impl ChannelService for VsockChannelService {
    async fn open(
        &self,
        sandbox: &SandboxValueObject,
        handler: Arc<dyn CallHandlerService>,
    ) -> Result<(), ChannelError> {
        let listener = UnixListener::bind(&sandbox.socket_path)
            .map_err(|error| ChannelError(error.to_string()))?;
        let listening = tokio::spawn(CallListener::new(handler).listen(listener));
        self.listening().insert(sandbox.slot, listening);
        Ok(())
    }

    async fn close(&self, sandbox: &SandboxValueObject) {
        let listening = self.listening().remove(&sandbox.slot);
        if let Some(task) = listening {
            end(task).await;
            warn_if_left(&sandbox.socket_path, fs::remove_file(&sandbox.socket_path));
        }
    }
}

/// Ends the task and, with it, every call it still has.
async fn end(task: JoinHandle<()>) {
    task.abort();
    let _ = task.await;
}

fn warn_if_left(path: &str, removed: io::Result<()>) {
    if let Err(error) = removed {
        log::warn!("the socket {path} stays: {error}");
    }
}

#[cfg(test)]
#[path = "vsock_channel_service_test.rs"]
mod vsock_channel_service_test;
