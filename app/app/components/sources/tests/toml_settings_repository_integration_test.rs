//! The settings as a real file, read through the component's entry.

use std::{collections::BTreeMap, fs, path::Path};

use sources::{SourcesConfig, SourcesGateway};

fn gateway(home: &Path) -> SourcesGateway {
    let environment = BTreeMap::from([("HOME".to_owned(), home.display().to_string())]);
    SourcesConfig {
        settings_path: home.join("settings.toml"),
        environment,
    }
    .build()
}

#[tokio::test]
async fn without_a_file_the_usual_limits_hold() {
    let home = tempfile::tempdir().unwrap();

    let limits = gateway(home.path()).read_limits().await.unwrap();

    assert_eq!(limits.timeout_seconds, 120);
    assert_eq!(limits.max_timeout_seconds, 600);
    assert_eq!(limits.result_bytes, 65_536);
}

#[tokio::test]
async fn a_change_of_the_file_holds_at_the_next_reading() {
    let home = tempfile::tempdir().unwrap();
    let file = home.path().join("settings.toml");
    let gateway = gateway(home.path());

    fs::write(&file, "[limits]\ntimeout_seconds = 5\n").unwrap();
    let first = gateway.read_limits().await.unwrap();
    fs::write(&file, "[limits]\ntimeout_secs = 5\n").unwrap();
    let broken = gateway.read_limits().await.unwrap_err();
    fs::write(&file, "[limits]\ntimeout_seconds = 7\n").unwrap();
    let corrected = gateway.read_limits().await.unwrap();

    assert_eq!(first.timeout_seconds, 5);
    assert_eq!(
        broken.to_string(),
        concat!(
            "~/settings.toml, line 2: unknown entry `timeout_secs`\n",
            "  known here: timeout_seconds, max_timeout_seconds, result_bytes"
        )
    );
    assert_eq!(corrected.timeout_seconds, 7);
}

#[tokio::test]
async fn a_file_that_cannot_be_read_is_a_mistake() {
    let home = tempfile::tempdir().unwrap();
    fs::create_dir(home.path().join("settings.toml")).unwrap();

    let mistake = gateway(home.path()).read_limits().await.unwrap_err();

    assert!(
        mistake
            .to_string()
            .starts_with("~/settings.toml: cannot read it: "),
        "{mistake}"
    );
}
