// codechi:test zut
use super::file_changes;
use crate::record::{FileChange, RecordFile, RecordOp};
use std::path::PathBuf;

fn record_file(op: RecordOp, destination: Option<&str>, old_hash: Option<&str>, new_hash: Option<&str>) -> RecordFile {
    RecordFile {
        op,
        path: PathBuf::from("src/a.rs"),
        destination: destination.map(PathBuf::from),
        old_content: None,
        old_hash: old_hash.map(String::from),
        new_hash: new_hash.map(String::from),
        link: None,
    }
}

fn change(op: RecordOp, path: &str, destination: Option<&str>, old: Option<&str>, new: Option<&str>) -> FileChange {
    FileChange {
        op,
        path: PathBuf::from(path),
        destination: destination.map(PathBuf::from),
        old_hash: old.map(String::from),
        new_hash: new.map(String::from),
    }
}

#[test]
fn file_changes_cases() {
    let rows = [
        (
            "write",
            record_file(RecordOp::Write, None, Some("aa"), Some("bb")),
            vec![change(RecordOp::Write, "src/a.rs", None, Some("aa"), Some("bb"))],
        ),
        (
            "delete",
            record_file(RecordOp::Delete, None, Some("aa"), None),
            vec![change(RecordOp::Delete, "src/a.rs", None, Some("aa"), None)],
        ),
        (
            "move",
            record_file(RecordOp::Move, Some("src/b.rs"), Some("aa"), None),
            vec![
                change(RecordOp::Move, "src/a.rs", Some("src/b.rs"), Some("aa"), None),
                change(RecordOp::Move, "src/b.rs", None, None, Some("aa")),
            ],
        ),
    ];
    let failed: Vec<_> = rows
        .iter()
        .filter(|(_, file, expected)| file_changes(file) != *expected)
        .map(|(name, file, _)| format!("{name}: got {:?}", file_changes(file)))
        .collect();
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
