use std::path::PathBuf;

use super::ProgramFolder;

fn folder(path: &str, user_home: Option<&str>) -> ProgramFolder {
    ProgramFolder {
        path: PathBuf::from(path),
        user_home: user_home.map(PathBuf::from),
    }
}

#[test]
fn a_folder_in_the_users_home_is_shown_with_a_tilde() {
    let folder = folder("/h/ann/.codemode-sandbox", Some("/h/ann"));

    assert_eq!(
        folder.settings(),
        PathBuf::from("/h/ann/.codemode-sandbox/settings.toml")
    );
    assert_eq!(folder.shown_settings(), "~/.codemode-sandbox/settings.toml");
}

#[test]
fn another_folder_is_shown_whole() {
    assert_eq!(
        folder("/short", Some("/h/ann")).shown_settings(),
        "/short/settings.toml"
    );
    assert_eq!(
        folder("/short", None).shown_settings(),
        "/short/settings.toml"
    );
}
