use super::{Document, SettingsLocation, line_of};

const TEXT: &str = r#"[limits]
result_bytes = 1

[[sources]]
name = "a"
[[sources]]
name = "b"
[sources.env]
HOST = "x"
"#;

#[test]
fn every_entry_is_found_on_its_line() {
    let document = Document::parse(TEXT).unwrap();
    let location = SettingsLocation::new(TEXT, &document);

    assert_eq!(location.of_limit("result_bytes"), Some(2));
    assert_eq!(location.of_limit("timeout_seconds"), None);
    assert_eq!(location.of_source(0, "name"), Some(5));
    assert_eq!(location.of_source(1, "command"), Some(7));
    assert_eq!(location.of_variable(1, "HOST"), Some(9));
}

#[test]
fn a_source_in_one_line_is_found_too() {
    let text = "\nsources = [{ name = \"a\", env = { HOST = \"x\" } }]\n";
    let document = Document::parse(text).unwrap();

    let line = SettingsLocation::new(text, &document).of_variable(0, "HOST");

    assert_eq!(line, Some(2));
}

#[test]
fn the_first_line_is_line_one() {
    assert_eq!(line_of("ab\ncd", &(0..1)), 1);
    assert_eq!(line_of("ab\ncd", &(3..4)), 2);
}
