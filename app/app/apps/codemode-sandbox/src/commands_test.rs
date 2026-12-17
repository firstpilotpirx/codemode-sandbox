use std::collections::BTreeMap;

use anyhow::anyhow;

use super::error_text;
use crate::environment::Environment;

fn colored() -> Environment {
    let variables = [("HOME", "/h/ann"), ("FORCE_COLOR", "1")];
    Environment {
        variables: BTreeMap::from(
            variables.map(|(name, value)| (name.to_owned(), value.to_owned())),
        ),
    }
}

#[test]
fn an_error_is_marked_and_the_settings_file_is_painted() {
    let mistake = anyhow!("~/.codemode-sandbox/settings.toml, line 2: wrong value");

    let text = error_text(&mistake, &colored());

    assert!(text.contains("31merror:"), "{text:?}");
    assert!(
        text.contains("36m~/.codemode-sandbox/settings.toml"),
        "{text:?}"
    );
    // WHY: the color ends right after the path, so something stands between the path and the comma.
    assert!(!text.contains("settings.toml, line 2"), "{text:?}");
    assert!(text.ends_with(", line 2: wrong value\n"), "{text:?}");
}

#[test]
fn another_error_is_shown_as_it_is() {
    let text = error_text(&anyhow!("no room"), &colored());

    assert!(text.ends_with(" no room\n"), "{text:?}");
}
