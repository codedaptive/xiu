// codechi:test zut
use crate::matches_whole_name::matches_whole_name;

type Row = (&'static str, &'static [u8], usize, usize, &'static str, bool, bool);

#[test]
fn matches_whole_name_rows() {
    let rows: [Row; 11] = [
        ("spaces and punctuation around", b"let x = Get();", 8, 11, "Get", false, true),
        ("identifier byte after", b"GetUser", 0, 3, "Get", false, false),
        ("identifier byte before", b"xGet", 1, 4, "Get", false, false),
        ("non-ASCII byte before", "\u{e9}Get".as_bytes(), 2, 5, "Get", false, false),
        ("text differs", b"Got()", 0, 3, "Get", false, false),
        ("out of bounds", b"Ge", 0, 3, "Get", false, false),
        ("start after end", b"Get", 3, 0, "Get", false, false),
        ("span is the whole file", b"Get", 0, 3, "Get", false, true),
        ("dollar before joins", b"$x", 1, 2, "x", true, false),
        ("dollar before separates", b"$x", 1, 2, "x", false, true),
        ("dollar after joins", b"x$", 0, 1, "x", true, false),
    ];
    for (case, content, start, end, old, dollar, expected) in rows {
        assert_eq!(matches_whole_name(content, start, end, old, dollar), expected, "{case}");
    }
}
