// codechi:test zut
use super::changed_span;

#[test]
fn changed_span_rows() {
    for (old, new, expected) in [
        ("a\nd\n", "a\nb\nc\nd\n", Some((2, 3))),
        ("a\nb\nc\n", "a\nc\n", Some((2, 2))),
        ("a\nb\n", "a\nb\nc\n", Some((3, 3))),
        ("a\nb\n", "a\nb\n", Some((2, 2))),
        ("a\n", "", None),
    ] {
        assert_eq!(changed_span(old, new).0, expected, "{old:?} -> {new:?}");
    }
}
