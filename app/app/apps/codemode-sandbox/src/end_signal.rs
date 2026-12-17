//! The system's ways to ask the program to end.

use std::io;

use tokio::signal::unix::{SignalKind, signal};

/// Ready when the program gets SIGTERM or SIGINT. From this call on neither ends it by itself.
///
/// # Errors
/// The system refuses to tell about a signal.
pub(crate) fn end_signal() -> io::Result<impl Future<Output = ()> + Send> {
    let mut terminate = signal(SignalKind::terminate())?;
    let mut interrupt = signal(SignalKind::interrupt())?;
    Ok(async move {
        tokio::select! {
            _ = terminate.recv() => {}
            _ = interrupt.recv() => {}
        }
    })
}

#[cfg(test)]
#[path = "end_signal_test.rs"]
mod end_signal_test;
