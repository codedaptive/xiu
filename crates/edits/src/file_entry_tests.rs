// codechi:test rit
use crate::{FileEntry, LinesChanged};
use files::Eol;
use serde_json::json;

#[test]
fn file_entry_serialises_to_spec_shape() {
    let entry = |old_hash: Option<&str>| FileEntry {
        path: "crates/a/src/x.rs".to_string(),
        old_hash: old_hash.map(str::to_string),
        new_hash: Some("bb22".to_string()),
        lines_changed: LinesChanged(Some((12, 19))),
        eol: Eol::Crlf,
    };
    let rows = [
        (
            entry(Some("aa11")),
            json!({"path": "crates/a/src/x.rs", "old_hash": "aa11", "new_hash": "bb22",
                   "lines_changed": [12, 19], "eol": "crlf"}),
        ),
        (
            entry(None),
            json!({"path": "crates/a/src/x.rs", "old_hash": null, "new_hash": "bb22",
                   "lines_changed": [12, 19], "eol": "crlf"}),
        ),
    ];
    for (entry, want) in rows {
        assert_eq!(serde_json::to_value(&entry).unwrap(), want, "{entry:?}");
    }
}
