//! The host's end of the channel: a Unix socket joined to a port of the VM.

mod call_listener;
mod call_request;
mod call_response;
pub(crate) mod vsock_channel_service;
