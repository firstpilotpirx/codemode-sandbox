use std::collections::BTreeMap;

use tokio::sync::{Mutex, watch};

use super::source_connection::{LiveSource, SourceConnection};
use crate::core::domain::{
    source_settings_value_object::SourceSettingsValueObject,
    source_unavailable_error::SourceUnavailableError,
};

/// The place of one source: empty before its first need, and until a new start after it died.
pub(super) struct SourceSlot {
    settings: SourceSettingsValueObject,
    connection: Mutex<Option<SourceConnection>>,
    retired: watch::Sender<bool>,
}

impl SourceSlot {
    pub(super) fn new(settings: SourceSettingsValueObject) -> Self {
        Self {
            settings,
            connection: Mutex::new(None),
            retired: watch::Sender::new(false),
        }
    }

    pub(super) fn settings(&self) -> &SourceSettingsValueObject {
        &self.settings
    }

    /// The running source. It is started when it does not run, once.
    pub(super) async fn live(
        &self,
        host: &BTreeMap<String, String>,
    ) -> Result<LiveSource, SourceUnavailableError> {
        let mut connection = self.connection.lock().await;
        if let Some(running) = connection.as_mut()
            && running.is_alive()
        {
            return Ok(running.live());
        }
        if let Some(dead) = connection.take() {
            dead.end().await;
        }
        let started = tokio::select! {
            biased;
            () = self.retirement() => Err(SourceUnavailableError("the program ends it".to_owned())),
            started = SourceConnection::start(&self.settings, host) => started,
        }?;
        Ok(connection.insert(started).live())
    }

    /// Ends the source and starts it never again.
    pub(super) async fn retire(&self) {
        self.retired.send_replace(true);
        let running = self.connection.lock().await.take();
        if let Some(running) = running {
            running.end().await;
        }
    }

    async fn retirement(&self) {
        self.retired
            .subscribe()
            .wait_for(|retired| *retired)
            .await
            .ok();
    }
}

#[cfg(test)]
#[path = "source_slot_test.rs"]
mod source_slot_test;
