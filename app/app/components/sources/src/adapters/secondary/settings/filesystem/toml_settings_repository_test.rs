use std::path::{Path, PathBuf};

use super::TomlSettingsRepository;

#[test]
fn a_path_below_the_home_folder_is_shown_short() {
    let path = PathBuf::from("/mac/anna/.codemode-sandbox/settings.toml");

    let below = TomlSettingsRepository::new(path.clone(), Some(Path::new("/mac/anna")));
    let outside = TomlSettingsRepository::new(path, Some(Path::new("/mac/other")));

    assert_eq!(below.shown_path, "~/.codemode-sandbox/settings.toml");
    assert_eq!(
        outside.shown_path,
        "/mac/anna/.codemode-sandbox/settings.toml"
    );
}
