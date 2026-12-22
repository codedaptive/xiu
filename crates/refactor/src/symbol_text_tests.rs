// codechi:test zut
use crate::{symbol_text, SymbolLineRange};

#[test]
fn symbol_text_rows() {
    let rows = [
        ("LF middle lines", "a\nb\nc\nd\n", 2, 3, "b\nc\n"),
        ("CRLF", "a\r\nb\r\nc\r\n", 2, 3, "b\r\nc\r\n"),
        ("no final newline", "a\nb\nc", 2, 3, "b\nc"),
        ("one line", "a\nb\nc\n", 2, 2, "b\n"),
        ("zero start", "a\nb\nc\n", 0, 2, "a\nb\n"),
    ];
    for (case, text, start_line, end_line, expected) in rows {
        assert_eq!(symbol_text(text, SymbolLineRange { start_line, end_line }), expected, "{case}");
    }
}
