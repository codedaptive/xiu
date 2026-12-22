// codechi:test zut
use crate::matches_whole_name::matches_whole_name;

/// A case label, the content, the span's start and end, the old name, and whether it matches.
type Row = (&'static str, &'static [u8], usize, usize, &'static str, bool);

#[test]
fn matches_whole_name_rows() {
    let rows: [Row; 8] = [
        ("spaces and punctuation around", b"let x = Get();", 8, 11, "Get", true),
        ("identifier byte after", b"GetUser", 0, 3, "Get", false),
        ("identifier byte before", b"xGet", 1, 4, "Get", false),
        ("non-ASCII byte before", "\u{e9}Get".as_bytes(), 2, 5, "Get", false),
        ("text differs", b"Got()", 0, 3, "Get", false),
        ("out of bounds", b"Ge", 0, 3, "Get", false),
        ("start after end", b"Get", 3, 0, "Get", false),
        ("span is the whole file", b"Get", 0, 3, "Get", true),
    ];
    for (case, content, start, end, old, expected) in rows {
        assert_eq!(matches_whole_name(content, start, end, old), expected, "{case}");
    }
}
