// codechi:test zut
use super::word::word;

#[test]
fn word_rows() {
    for (text, expected) in [
        ("abc def", "abc"),
        ("_x1+y", "_x1"),
        ("(a", ""),
        ("", ""),
        ("return x", "return"),
        ("été(1)", "été"),
        ("9lives", "9lives"),
    ] {
        assert_eq!(word(text), expected, "{text:?}");
    }
}
