// codechi:test zut
use super::removed_line_change;

#[test]
fn removed_line_change_rows() {
    for (label, removed, first, expected) in [
        ("first line", &b"a\nb\n"[..], 1, Some((1, 1))),
        ("clamped to line count", &b"a\nb\n"[..], 3, Some((2, 2))),
        ("unterminated line", &b"x"[..], 1, Some((1, 1))),
        ("empty content", &b""[..], 2, None),
    ] {
        assert_eq!(removed_line_change(removed, first), expected, "{label}");
    }
}
