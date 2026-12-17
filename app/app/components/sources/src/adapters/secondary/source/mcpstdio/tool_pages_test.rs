use serde_json::json;

use super::ToolPages;

#[test]
fn the_pages_come_together_in_one_list() {
    let mut pages = ToolPages::default();
    assert!(pages.goes_on());
    assert_eq!(pages.cursor(), None);

    pages.add(&json!({ "tools": [{ "name": "ping" }], "nextCursor": "second" }));
    assert!(pages.goes_on());
    assert_eq!(pages.cursor().as_deref(), Some("second"));

    pages.add(&json!({ "tools": [{ "name": "pong" }, { "title": "nameless" }] }));
    assert!(!pages.goes_on());

    let tools = pages.into_tools().unwrap();
    let names: Vec<&str> = tools.iter().map(|tool| tool.name.as_str()).collect();
    assert_eq!(names, ["ping", "pong"]);
}

#[test]
fn a_list_without_an_end_is_refused() {
    let mut pages = ToolPages::default();
    let mut read = 0;
    while pages.goes_on() {
        pages.add(&json!({ "tools": [], "nextCursor": "again" }));
        read += 1;
    }

    assert_eq!(read, 64);
    assert_eq!(
        pages.into_tools(),
        Err("its list of functions does not end".to_owned())
    );
}
