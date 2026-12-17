// codechi:test zut
//! stop_after: a positive integer stops after that many items; unset, zero or anything else has no effect.

use super::stop_after;

#[test]
fn stop_after_cases() {
    let cases = [
        ("unset", None, None),
        ("one", Some("1"), Some(1)),
        ("two", Some("2"), Some(2)),
        ("zero", Some("0"), None),
        ("negative", Some("-1"), None),
        ("a word", Some("two"), None),
        ("empty", Some(""), None),
        ("spaced", Some(" 2"), None),
    ];
    for (name, value, expected) in cases {
        assert_eq!(stop_after(value), expected, "{name}");
    }
}
