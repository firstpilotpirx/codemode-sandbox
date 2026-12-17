//! Hears at once that the agent closed its side.

use std::io;
use std::pin::Pin;
use std::task::{Context, Poll, ready};

use tokio::io::{AsyncRead, ReadBuf};
use tokio_util::sync::CancellationToken;

/// Reads from `inner` and cancels `closed` at its end or at a read error. The MCP library itself
/// first waits some seconds for running requests, and a script may run much longer.
pub(super) struct ClosingReader<R> {
    inner: R,
    closed: CancellationToken,
}

impl<R> ClosingReader<R> {
    pub(super) const fn new(inner: R, closed: CancellationToken) -> Self {
        Self { inner, closed }
    }
}

impl<R: AsyncRead + Unpin> AsyncRead for ClosingReader<R> {
    fn poll_read(
        mut self: Pin<&mut Self>,
        context: &mut Context<'_>,
        buffer: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let room = buffer.remaining();
        let outcome = ready!(Pin::new(&mut self.inner).poll_read(context, buffer));
        if room > 0 && buffer.remaining() == room {
            self.closed.cancel();
        }
        Poll::Ready(outcome)
    }
}

#[cfg(test)]
#[path = "closing_reader_test.rs"]
mod closing_reader_test;
