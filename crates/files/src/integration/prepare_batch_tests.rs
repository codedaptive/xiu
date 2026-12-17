// codechi:test zit
//! prepare_batch: the pending record and changes for a write, move, delete and create; a repeat recognised, an
//! undone batch prepared again; a path named twice, a missing path and a destination taken by a file or a folder
//! refused.

use crate::batch::{prepare_batch, BatchItem, BatchOutcome};
use crate::record::{BatchRecord, BatchState, FileChange, RecordFile, RecordOp};
use crate::walls::Fence;
use super::scratch_dir_tests::ScratchDir;
use crate::FilesError;
use std::fs;

const ID: &str = "4bb24efc9641afc5ded1ca77eabb6e2fcf062d2112ccd61bd8bd6acd89180bae"; // "batch"
const OLD: &str = "01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee"; // "old\n"
const NEW: &str = "7aa7a5359173d05b63cfd682e3c38487f3cb4f7f1d60659fe59fab1505977d4c"; // "new\n"

fn some(text: &str) -> Option<String> {
    Some(text.to_string())
}

fn write(path: &str, old_hash: Option<String>) -> BatchItem {
    BatchItem::Write { path: path.into(), old_hash, bytes: b"new\n".to_vec() }
}

fn file(op: RecordOp, path: &str, destination: Option<&str>, old: bool, new_hash: Option<String>) -> RecordFile {
    RecordFile {
        op,
        path: path.into(),
        destination: destination.map(Into::into),
        old_content: old.then(|| "6f6c640a".to_string()),
        old_hash: old.then(|| OLD.to_string()),
        new_hash,
        link: None,
    }
}

fn change(op: RecordOp, path: &str, destination: Option<&str>, old: Option<String>, new: Option<String>) -> FileChange {
    FileChange { op, path: path.into(), destination: destination.map(Into::into), old_hash: old, new_hash: new }
}

fn record(state: BatchState, files: Vec<RecordFile>) -> BatchRecord {
    BatchRecord { batch_id: ID.to_string(), state, files }
}

fn outcome(files: Vec<FileChange>, already_done: bool) -> BatchOutcome {
    BatchOutcome { batch_id: ID.to_string(), files, already_done }
}

#[test]
fn prepare_batch_cases() {
    let move_item = |destination: &str| BatchItem::Move {
        path: "m.txt".into(),
        destination: destination.into(),
        old_hash: some(OLD),
    };
    let all_ops = vec![
        write("a.txt", some(OLD)),
        move_item("sub/n.txt"),
        BatchItem::Delete { path: "d.txt".into(), old_hash: some(OLD) },
        write("c.txt", None),
    ];
    let all_ops_record = record(BatchState::Pending, vec![
        file(RecordOp::Write, "a.txt", None, true, some(NEW)),
        file(RecordOp::Move, "m.txt", Some("sub/n.txt"), true, None),
        file(RecordOp::Delete, "d.txt", None, true, None),
        file(RecordOp::Write, "c.txt", None, false, some(NEW)),
    ]);
    let all_ops_changes = vec![
        change(RecordOp::Write, "a.txt", None, some(OLD), some(NEW)),
        change(RecordOp::Move, "m.txt", Some("sub/n.txt"), some(OLD), some(OLD)),
        change(RecordOp::Delete, "d.txt", None, some(OLD), None),
        change(RecordOp::Write, "c.txt", None, None, some(NEW)),
    ];
    let a_file = vec![file(RecordOp::Write, "a.txt", None, true, some(NEW))];
    let a_change = vec![change(RecordOp::Write, "a.txt", None, some(OLD), some(NEW))];
    let done = record(BatchState::Done, a_file.clone());
    let cases = [
        ("all ops", None, "old\n", all_ops, Ok((all_ops_record, outcome(all_ops_changes, false)))),
        ("repeat", Some(&done), "new\n", vec![write("a.txt", some(OLD))], Ok((done.clone(), outcome(a_change.clone(), true)))),
        ("undone, again", Some(&done), "old\n", vec![write("a.txt", some(OLD))], Ok((record(BatchState::Pending, a_file), outcome(a_change, false)))),
        ("named twice", None, "old\n", vec![write("a.txt", some(OLD)), move_item("a.txt")], Err("refused a.txt: named twice in the batch")),
        ("delete absent", None, "old\n", vec![BatchItem::Delete { path: "x.txt".into(), old_hash: None }], Err("missing x.txt")),
        ("write onto a folder", None, "old\n", vec![write("f", None)], Err("refused f: is a folder")),
        ("move onto a file", None, "old\n", vec![move_item("a.txt")], Err("exists a.txt")),
        ("move onto a folder", None, "old\n", vec![move_item("f")], Err("exists folder f")),
    ];
    for (name, saved, a_text, items, expected) in cases {
        let dir = ScratchDir::new();
        for (path, text) in [("a.txt", a_text), ("m.txt", "old\n"), ("d.txt", "old\n")] {
            fs::write(dir.path().join(path), text).unwrap();
        }
        fs::create_dir(dir.path().join("f")).unwrap();
        if let Some(saved) = saved {
            fs::create_dir_all(dir.path().join(".xiu/batches")).unwrap();
            fs::write(dir.path().join(format!(".xiu/batches/{ID}.json")), serde_json::to_vec(saved).unwrap()).unwrap();
        }
        let prepared = prepare_batch(dir.path(), Fence { walls: None }, b"batch", &items).map_err(|error| match error {
            FilesError::Refused { path, reason } => format!("refused {}: {reason}", path.display()),
            FilesError::Missing { path } => format!("missing {}", path.display()),
            FilesError::Exists { path, folder } => format!("exists {}{}", if folder { "folder " } else { "" }, path.display()),
            FilesError::Disk { path, action, .. } => format!("disk {action} {}", path.display()),
            other => format!("{other:?}"),
        });
        assert_eq!(prepared, expected.map_err(str::to_string), "{name}");
    }
}
