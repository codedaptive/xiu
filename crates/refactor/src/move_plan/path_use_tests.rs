// codechi:test zut
use super::{path_form::PathForm, path_use};
use ting::{PlaceKind, ReferencePlace};

#[test]
fn qualified_at_utf16_column() {
    use PathForm::{Bare, Dotted, Path, Unread};
    let path = |start, end, segments: &[&str]| Some(Path {
        start, end, segments: segments.iter().map(|s| (*s).into()).collect(),
    });
    let rows = [
        ("crate", "crate::a::f", 10, path(7, 17, &["crate", "a"])),
        ("nested", "a::b::f", 6, path(7, 13, &["a", "b"])),
        ("parenthesized", "(lib::a::f)", 9, path(8, 16, &["lib", "a"])),
        ("type colon", "let v:crate::a::f", 16, path(13, 23, &["crate", "a"])),
        ("utf16", "𐐀 crate::a::f", 13, path(12, 22, &["crate", "a"])),
        ("dotted", "m.f", 2, Some(Dotted)),
        ("bare", "f", 0, Some(Bare)),
        ("space after dot", "a. f", 3, Some(Bare)),
        ("self", "self::f", 6, Some(Unread)),
        ("super", "super::f", 7, Some(Unread)),
        ("leading separator", "::a::f", 5, Some(Unread)),
        ("qualified", "<T as Tr>::f", 11, Some(Unread)),
        ("space after separator", "a:: f", 4, Some(Unread)),
        ("space before separator", "a ::f", 4, Some(Unread)),
        ("comment", "a::/* c */f", 10, Some(Unread)),
        ("outside line", "f", 2, None),
    ];
    for (name, text, col, expected) in rows {
        let place = ReferencePlace { file: "f".into(), line: 2, col, end_col: col + 1,
            kind: PlaceKind::Use, verified: true };
        assert_eq!(path_use(&format!("first\r\n{text}"), &place), expected, "{name}");
    }
}
