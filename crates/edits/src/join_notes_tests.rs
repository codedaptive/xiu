// codechi:test zut
use crate::join_notes::join_notes;

#[test]
fn joins_notes_in_order() {
    for (name, notes, want) in [
        ("none", vec![], None),
        ("one", vec!["a"], Some("a")),
        ("two", vec!["a", "b"], Some("a; b")),
        ("three", vec!["a", "b", "c"], Some("a; b; c")),
    ] {
        assert_eq!(join_notes(notes.into_iter().map(String::from)).as_deref(), want, "{name}");
    }
}
