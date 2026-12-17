//! Unit tests of the bookkeeping; the integration test covers real connections.

use super::VsockChannelService;
use crate::core::application::channel_service::ChannelService;
use crate::core::domain::sandbox_value_object::SandboxValueObject;

#[tokio::test]
async fn closing_what_was_never_opened_does_nothing() {
    let channels = VsockChannelService::default();
    let sandbox = SandboxValueObject {
        slot: 1,
        socket_path: "/nowhere/s".to_owned(),
    };

    channels.close(&sandbox).await;

    assert!(channels.listening().is_empty());
}
