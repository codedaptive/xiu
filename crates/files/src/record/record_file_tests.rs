//! RecordFile's JSON: every field named, null for None, and parsed back equal.

use super::{RecordFile, RecordOp};
use std::path::PathBuf;

#[test]
fn record_file_json() {
    let cases = [
        (
            "write",
            RecordFile {
                op: RecordOp::Write,
                path: PathBuf::from("a.txt"),
                destination: None,
                old_content: Some("6f6c640a".to_string()),
                old_hash: Some("aa".to_string()),
                new_hash: Some("bb".to_string()),
            },
            r#"{"op":"write","path":"a.txt","destination":null,"old_content":"6f6c640a","old_hash":"aa","new_hash":"bb"}"#,
        ),
        (
            "move",
            RecordFile {
                op: RecordOp::Move,
                path: PathBuf::from("src/a.rs"),
                destination: Some(PathBuf::from("src/b.rs")),
                old_content: Some("".to_string()),
                old_hash: Some("aa".to_string()),
                new_hash: None,
            },
            r#"{"op":"move","path":"src/a.rs","destination":"src/b.rs","old_content":"","old_hash":"aa","new_hash":null}"#,
        ),
    ];
    for (name, file, json) in cases {
        assert_eq!(serde_json::to_string(&file).unwrap(), json, "{name}");
        assert_eq!(serde_json::from_str::<RecordFile>(json).unwrap(), file, "{name}");
    }
}
