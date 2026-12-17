use std::path::PathBuf;

use super::{ScriptsConfig, ScriptsConfigError};
use crate::adapters::primary::preparation::cli::terminal_style::TerminalStyle;

const LONGER_THAN_A_SOCKET_PATH: usize = 120;
const PLAIN: TerminalStyle = TerminalStyle {
    is_colored: false,
    is_live: false,
};

fn config(home: &str) -> ScriptsConfig {
    ScriptsConfig {
        home: PathBuf::from(home),
        settings_path: "settings.toml".to_owned(),
    }
}

#[test]
fn a_folder_too_long_for_sockets_is_refused() {
    let home = "x".repeat(LONGER_THAN_A_SOCKET_PATH);

    let outcome = config(&home).setup_command(Box::new(std::io::sink()), PLAIN);

    assert!(matches!(outcome, Err(ScriptsConfigError::HomeFolder(_))));
}

#[test]
fn wiring_alone_makes_no_folder() {
    let outcome = config("a-folder-nobody-made").setup_command(Box::new(std::io::sink()), PLAIN);

    assert!(outcome.is_ok());
    assert!(!PathBuf::from("a-folder-nobody-made").exists());
}
