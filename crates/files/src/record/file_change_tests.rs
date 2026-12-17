// codechi:test zit
//! FileChange's JSON: every field named, null for None.

use super::{FileChange, RecordOp};
use std::path::PathBuf;

#[test]
fn file_change_json() {
    let cases = [
        (
            FileChange {
                op: RecordOp::Move,
                path: PathBuf::from("a.rs"),
                destination: Some(PathBuf::from("b.rs")),
                old_hash: Some("aa".to_string()),
                new_hash: Some("aa".to_string()),
            },
            r#"{"op":"move","path":"a.rs","destination":"b.rs","old_hash":"aa","new_hash":"aa"}"#,
        ),
        (
            FileChange {
                op: RecordOp::Write,
                path: PathBuf::from("new.rs"),
                destination: None,
                old_hash: None,
                new_hash: Some("bb".to_string()),
            },
            r#"{"op":"write","path":"new.rs","destination":null,"old_hash":null,"new_hash":"bb"}"#,
        ),
    ];
    for (change, json) in cases {
        assert_eq!(serde_json::to_string(&change).unwrap(), json, "{change:?}");
    }
}
