use super::{FunctionIdValueObject, SourceNameValueObject};

fn github() -> SourceNameValueObject {
    SourceNameValueObject::try_from("github".to_owned()).unwrap()
}

#[test]
fn the_id_is_the_source_and_the_tool() {
    let id = FunctionIdValueObject::of_tool(&github(), "search_issues");

    assert_eq!(id.to_string(), "github.search_issues");
    assert_eq!(id.source(), Some("github"));
}

#[test]
fn a_character_a_script_cannot_write_becomes_an_underscore() {
    let id = FunctionIdValueObject::of_tool(&github(), "get-issue/by.n\u{fa}mber 2");

    assert_eq!(id.to_string(), "github.get_issue_by_n_mber_2");
}

#[test]
fn a_numbered_id_ends_with_its_number() {
    let id = FunctionIdValueObject::of_tool(&github(), "get_issue").numbered(2);

    assert_eq!(id.to_string(), "github.get_issue_2");
}

#[test]
fn a_text_without_a_dot_names_no_source() {
    assert_eq!(
        FunctionIdValueObject::from("github".to_owned()).source(),
        None
    );
}
