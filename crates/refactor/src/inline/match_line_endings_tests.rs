// codechi:test zut
use super::match_line_endings::match_line_endings;

#[test]
fn match_line_endings_rows() {
    for (label, text, file, expected) in [
        ("LF first", "a\r\nb\n", "x\ny\r\n", "a\nb\n"),
        ("CRLF first", "a\nb\r\n", "x\r\ny\n", "a\r\nb\r\n"),
        ("no file break", "a\r\nb", "x", "a\nb"),
        ("no text break", "a + b", "x\r\n", "a + b"),
    ] {
        assert_eq!(match_line_endings(text, file.as_bytes()), expected, "{label}");
    }
}
