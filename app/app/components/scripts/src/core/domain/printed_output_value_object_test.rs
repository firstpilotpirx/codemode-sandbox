use super::PrintedOutputValueObject;

fn printed(limit: usize, pieces: &[&[u8]]) -> PrintedOutputValueObject {
    let mut output = PrintedOutputValueObject::new(limit);
    for piece in pieces {
        output.push(piece);
    }
    output
}

#[test]
fn a_short_output_is_whole() {
    let output = printed(5, &[b"ab", b"cde"]);
    assert_eq!(output.text(), "abcde");
    assert!(!output.is_cut());
}

#[test]
fn a_long_output_is_cut_and_counted() {
    let output = printed(4, &[b"abc", b"def", b"ghi"]);
    assert_eq!(output.text(), "abcd");
    assert!(output.is_cut());
    assert_eq!((output.total_bytes(), output.limit()), (9, 4));
}

#[test]
fn a_cut_never_splits_a_character() {
    assert_eq!(printed(4, &["abcя".as_bytes()]).text(), "abc");
    assert_eq!(printed(5, &["aя€x".as_bytes()]).text(), "aя");
}

#[test]
fn bytes_that_are_no_text_do_not_stop_the_result() {
    assert_eq!(printed(9, &[b"a\xffb"]).text(), "a\u{fffd}b");
}

#[test]
fn nothing_printed_is_empty() {
    assert!(printed(4, &[]).is_empty());
    assert!(!printed(0, &[b"x"]).is_empty());
}
