// codechi:test zut
use crate::newlines_before::newlines_before;

#[test]
fn counts_lf_bytes_before_the_offset() {
    for (name, text, at, want) in [
        ("empty", "", 0, 0),
        ("no newline", "abc", 3, 0),
        ("lf", "a\nb", 2, 1),
        ("crlf", "a\r\nb", 3, 1),
        ("middle excludes the newline at the offset", "a\nb\nc", 3, 1),
        ("at length", "a\nb\n", 4, 2),
    ] {
        assert_eq!(newlines_before(text.as_bytes(), at), want, "{name}");
    }
}
