use std::{collections::BTreeMap, path::PathBuf};

use super::SourcesConfig;

#[test]
fn no_debug_text_holds_a_value_of_the_environment() {
    let config = SourcesConfig {
        settings_path: PathBuf::from("settings.toml"),
        environment: BTreeMap::from([("GITHUB".to_owned(), "hidden-value".to_owned())]),
    };

    let before = format!("{config:?}");
    let after = format!("{:?}", config.build());

    assert!(before.contains("settings.toml"), "{before}");
    assert!(!before.contains("hidden"), "{before}");
    assert!(!after.contains("hidden"), "{after}");
}
