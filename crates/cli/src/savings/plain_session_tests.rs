// codechi:test zut
use super::plain_session;

#[test]
fn plain_session_keeps_only_plain_names() {
    let rows = [
        (None, None),
        (Some(""), None),
        (Some("lead-7"), Some("lead-7")),
        (Some("a.b"), Some("a.b")),
        (Some("a/b"), None),
        (Some("a\\b"), None),
        (Some("c:x"), None),
        (Some("a\0b"), None),
        (Some(".."), None),
        (Some("x..y"), None),
    ];
    for (value, want) in rows {
        assert_eq!(plain_session(value), want, "{value:?}");
    }
}
