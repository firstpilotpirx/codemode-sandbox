use super::ScriptValueObject;

#[test]
fn the_test_script_is_one_line_of_python() {
    let script = ScriptValueObject::test_script();
    assert_eq!(script.code.lines().count(), 1);
    assert!(script.code.starts_with("print("));
}
