// codechi:test zut
use super::is_absolute;

#[test]
fn is_absolute_cases() {
    for (path, expected) in [
        ("/a", true),
        (r"\a", true),
        ("C:x", true),
        (r"c:\x", true),
        ("1:x", false),
        ("a/b", false),
        ("", false),
        (":a", false),
    ] {
        assert_eq!(is_absolute(path), expected, "{path:?}");
    }
}
