use std::{collections::BTreeMap, time::Duration};

use super::{SourceSettingsValueObject, SourceSlot};
use crate::core::domain::source_name_value_object::SourceNameValueObject;

fn slot(program: &str) -> SourceSlot {
    SourceSlot::new(SourceSettingsValueObject {
        name: SourceNameValueObject::try_from("test".to_owned()).unwrap(),
        program: program.to_owned(),
        arguments: Vec::new(),
        environment: BTreeMap::new(),
        environment_from: BTreeMap::new(),
        call_timeout: Duration::from_secs(1),
    })
}

#[tokio::test]
async fn a_retired_source_never_starts() {
    let slot = slot("no-such-program");
    slot.retire().await;

    let error = slot.live(&BTreeMap::new()).await.err().unwrap();

    assert_eq!(error.to_string(), "the program ends it");
}

#[tokio::test]
async fn a_source_that_did_not_start_is_tried_again() {
    let slot = slot("no-such-program");

    for _ in 0..2 {
        let error = slot.live(&BTreeMap::new()).await.err().unwrap();
        assert_eq!(error.to_string(), "command not found: no-such-program");
    }
    assert_eq!(slot.settings().program, "no-such-program");
}
