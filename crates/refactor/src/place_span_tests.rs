// codechi:test zut
use super::place_span;

#[test]
fn spans_are_absolute_bytes_from_utf16_columns() {
    for (text, line, col, end, expected) in [
        ("a Get", 1, 2, 5, Some((2, 5))),
        ("a Get", 1, 5, 2, None),
        ("a\r\nb\r\nGet\r\n", 3, 0, 3, Some((6, 9))),
        ("é𐐀Get", 1, 3, 6, Some((6, 9))),
        ("é𐐀Get", 1, 2, 6, None),
        ("é𐐀Get", 1, 0, 2, None),
        ("Get\r\n", 1, 0, 4, None),
        ("Get", 2, 0, 1, None),
        ("Get", 0, 0, 1, None),
    ] {
        assert_eq!(place_span(text.as_bytes(), line, col, end), expected, "{text}:{line}:{col}");
    }
}
