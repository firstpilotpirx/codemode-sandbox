use std::{collections::BTreeMap, time::Duration};

use super::{SourceNameValueObject, SourceSettingsValueObject};

#[test]
fn the_debug_text_hides_every_value() {
    let settings = SourceSettingsValueObject {
        name: SourceNameValueObject::try_from("github".to_owned()).unwrap(),
        program: "github-mcp-server".to_owned(),
        arguments: vec!["hidden-argument".to_owned()],
        environment: BTreeMap::from([("HOST".to_owned(), "hidden-host".to_owned())]),
        environment_from: BTreeMap::from([("TOKEN".to_owned(), "hidden-name".to_owned())]),
        call_timeout: Duration::from_secs(30),
    };

    let text = format!("{settings:?}");

    assert!(text.contains("TOKEN") && text.contains("HOST"), "{text}");
    assert!(!text.contains("hidden"), "{text}");
}
