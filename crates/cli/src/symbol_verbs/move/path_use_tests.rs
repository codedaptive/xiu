// codechi:test rit
use super::path_use;
use ting::{PlaceKind, ReferencePlace};

#[test]
fn qualified_at_utf16_column() {
    for (text, col, expected) in [("m.x", 2, true), ("a::b::x", 6, true), ("x", 0, false),
        ("𐐀.x", 3, true), ("a. x", 3, false)] {
        let place = ReferencePlace { file: "f".into(), line: 2, col, end_col: col + 1,
            kind: PlaceKind::Use, verified: true };
        assert_eq!(path_use(&format!("first\r\n{text}"), &place), Some(expected), "{text}");
    }
}
