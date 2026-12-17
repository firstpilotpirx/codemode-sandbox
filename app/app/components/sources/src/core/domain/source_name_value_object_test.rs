use super::{InvalidSourceNameError, SourceNameValueObject};

#[test]
fn a_name_a_script_can_write_is_taken() {
    let name = SourceNameValueObject::try_from("my_source2".to_owned()).unwrap();

    assert_eq!(name.as_str(), "my_source2");
    assert_eq!(name.to_string(), "my_source2");
}

#[test]
fn a_name_a_script_cannot_write_is_refused() {
    for name in ["", "my-source", "2nd", "a.b", "k\u{e4}se"] {
        assert_eq!(
            SourceNameValueObject::try_from(name.to_owned()),
            Err(InvalidSourceNameError),
            "{name}"
        );
    }
}
