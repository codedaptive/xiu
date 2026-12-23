// codechi:test zut
use super::file_change_from_record;
use crate::answer::FileChange;
use edits::LinesChanged;
use files::{FileChange as RecordChange, RecordOp};
use std::path::PathBuf;

fn answer_file(path: &str, old_hash: Option<&str>, new_hash: Option<&str>) -> FileChange {
    FileChange {
        path: path.to_string(),
        old_hash: old_hash.map(str::to_string),
        old_chars: 0,
        new_hash: new_hash.map(str::to_string),
        lines_changed: LinesChanged(None),
        eol: None,
    }
}

#[test]
fn file_change_from_record_gives_the_path_with_forward_slashes_and_both_hashes() {
    let rows = [
        (RecordOp::Write, ["src", "a.rs"].iter().collect::<PathBuf>(), Some("h1"), Some("h0"),
         answer_file("src/a.rs", Some("h1"), Some("h0"))),
        (RecordOp::Write, PathBuf::from("b.txt"), None, Some("h2"), answer_file("b.txt", None, Some("h2"))),
        (RecordOp::Delete, ["moved", "b.txt"].iter().collect::<PathBuf>(), Some("h2"), None,
         answer_file("moved/b.txt", Some("h2"), None)),
    ];
    for (op, path, old_hash, new_hash, want) in rows {
        let change = RecordChange {
            op,
            path,
            destination: None,
            old_hash: old_hash.map(str::to_string),
            new_hash: new_hash.map(str::to_string),
        };
        assert_eq!(file_change_from_record(&change), want, "{change:?}");
    }
}
