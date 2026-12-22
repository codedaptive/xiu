// codechi:test zut
use super::{call_paths, CheckedCall};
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
    let rows: Vec<(&str, CheckedCall, Option<&files::BatchOutcome>, Vec<&str>)> = vec![
        ("write", CheckedCall::Write(write), None, vec!["w/x.txt"]),
        ("edit-file", CheckedCall::EditFile(edit_file("./a/../f.txt")), None, vec!["./a/../f.txt"]),
        ("undo", CheckedCall::Undo, Some(&undone), vec!["src/a.txt", "old/b.txt", "new/sub/b.txt"]),
        ("undo without a plan", CheckedCall::Undo, None, vec![]),
        ("rename", CheckedCall::Rename(crate::symbol_verbs::RenameRequest {
            symbol: "f".into(), new_name: "g".into(), dry_run: false,
        }), None, vec![]),
        ("move", CheckedCall::Move(crate::symbol_verbs::MoveRequest {
            symbol: "lib.rs::f".into(), target_path: "src/util.rs".into(), dry_run: false,
        }), None, vec![]),
        ("inline", CheckedCall::Inline(crate::symbol_verbs::InlineRequest {
            symbol: "lib.rs::f".into(), delete: true, dry_run: false,
        }), None, vec![]),
        ("delete", CheckedCall::Delete(crate::symbol_verbs::DeleteRequest {
            symbol: "lib.rs::f".into(), cascade: refactor::CascadeMode::Apply, allow_test_callers: false, dry_run: false,
        }), None, vec![]),
        ("unavailable", CheckedCall::Unavailable, None, vec![]),
    ];
    for (row, checked, undo, want) in rows {
        assert_eq!(call_paths(&checked, undo), want, "{row}");
    }
}
