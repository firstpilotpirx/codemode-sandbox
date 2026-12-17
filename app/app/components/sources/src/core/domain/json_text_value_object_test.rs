use super::JsonTextValueObject;

#[test]
fn the_text_stays_as_it_was() {
    let text = JsonTextValueObject::from_checked("[1, 2]".to_owned());

    assert_eq!(text.as_str(), "[1, 2]");
    assert_eq!(text.into_text(), "[1, 2]");
}
