use super::ErrorTailValueObject;

const ERROR_TAIL_BYTES: usize = 8192;

#[test]
fn a_short_error_is_whole() {
    let mut tail = ErrorTailValueObject::default();
    tail.push(b"Name");
    tail.push(b"Error");
    assert_eq!(tail.text(), "NameError");
}

#[test]
fn the_end_of_a_long_error_is_kept() {
    let mut tail = ErrorTailValueObject::default();
    tail.push(&vec![b'a'; ERROR_TAIL_BYTES]);
    tail.push(b"the end");
    let text = tail.text();
    assert_eq!(text.len(), ERROR_TAIL_BYTES);
    assert!(text.ends_with("athe end"));
}

#[test]
fn the_kept_end_starts_at_a_whole_character() {
    let mut tail = ErrorTailValueObject::default();
    tail.push("€".as_bytes());
    tail.push(&vec![b'a'; ERROR_TAIL_BYTES - 1]);
    assert_eq!(tail.text(), "a".repeat(ERROR_TAIL_BYTES - 1));
}
