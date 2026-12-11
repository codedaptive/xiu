use super::{call_paths, CheckedCall};
use crate::batch_verbs::BatchItemRequest;
use edits::{EditFileRequest, WriteRequest};
use std::path::PathBuf;

fn edit_file(path: &str) -> EditFileRequest {
    EditFileRequest {
        path: path.to_string(),
        old_string: "old".to_string(),
        new_string: "new".to_string(),
        replace_all: false,
        base_hash: None,
        dry_run: false,
    }
}

fn change(op: files::RecordOp, path: &str, destination: Option<&str>) -> files::FileChange {
    files::FileChange {
        op,
        path: path.split('/').collect::<PathBuf>(),
        destination: destination.map(|to| to.split('/').collect::<PathBuf>()),
        old_hash: None,
        new_hash: None,
    }
}

#[test]
fn call_paths_names_each_path_the_command_works_on() {
    let undone = files::BatchOutcome {
        batch_id: "1".repeat(64),
        files: vec![
            change(files::RecordOp::Write, "src/a.txt", None),
            change(files::RecordOp::Move, "old/b.txt", Some("new/sub/b.txt")),
        ],
        already_done: false,
    };
    let write = WriteRequest { path: "w/x.txt".to_string(), content: String::new(), base_hash: None, dry_run: false };
    let batch = vec![
        BatchItemRequest::Edit,
        BatchItemRequest::EditFile(edit_file("e.txt")),
        BatchItemRequest::MoveFile { path: "m.txt".to_string(), destination: "d/m.txt".to_string(), expected_hash: None },
        BatchItemRequest::DeleteFile { path: "gone.txt".to_string(), expected_hash: None },
    ];
    let rows: Vec<(&str, CheckedCall, Option<&files::BatchOutcome>, Vec<&str>)> = vec![
        ("write", CheckedCall::Write(write), None, vec!["w/x.txt"]),
        ("edit-file", CheckedCall::EditFile(edit_file("./a/../f.txt")), None, vec!["./a/../f.txt"]),
        ("batch", CheckedCall::Batch(batch), None, vec!["e.txt", "m.txt", "d/m.txt", "gone.txt"]),
        ("undo", CheckedCall::Undo, Some(&undone), vec!["src/a.txt", "old/b.txt", "new/sub/b.txt"]),
        ("undo without a plan", CheckedCall::Undo, None, vec![]),
        ("unavailable", CheckedCall::Unavailable, None, vec![]),
    ];
    for (row, checked, undo, want) in rows {
        assert_eq!(call_paths(&checked, undo), want, "{row}");
    }
}
