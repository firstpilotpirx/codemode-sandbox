use super::SettingsRecord;

#[test]
fn every_entry_of_the_file_is_read() {
    let record: SettingsRecord = toml_edit::de::from_str(
        r#"
            [limits]
            timeout_seconds = 1
            max_timeout_seconds = 2
            result_bytes = 3

            [[sources]]
            name = "github"
            command = ["github-mcp-server", "stdio"]
            env = { HOST = "hidden-host" }
            env_from = { GITHUB = "hidden-name" }
            call_timeout_seconds = 4
        "#,
    )
    .unwrap();

    let source = &record.sources[0];
    assert_eq!(record.limits.timeout_seconds, Some(1));
    assert_eq!(record.limits.max_timeout_seconds, Some(2));
    assert_eq!(record.limits.result_bytes, Some(3));
    assert_eq!(source.name, "github");
    assert_eq!(source.command, ["github-mcp-server", "stdio"]);
    assert_eq!(source.env["HOST"], "hidden-host");
    assert_eq!(source.env_from["GITHUB"], "hidden-name");
    assert_eq!(source.call_timeout_seconds, Some(4));
    assert!(!format!("{record:?}").contains("hidden"));
}
