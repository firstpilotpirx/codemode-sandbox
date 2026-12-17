use super::SettingsMistakeError;

#[test]
fn the_text_is_shown_as_it_is() {
    let error = SettingsMistakeError("settings.toml, line 2: a mistake".to_owned());

    assert_eq!(error.to_string(), "settings.toml, line 2: a mistake");
}
