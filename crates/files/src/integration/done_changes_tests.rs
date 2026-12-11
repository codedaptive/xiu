//! A finished batch's changes come from its record only while its results remain on disk.

use super::scratch_dir_tests::ScratchDir;
use crate::batch::{apply_batch_within, done_changes, BatchItem};
use crate::record::{FileChange, RecordOp};
use std::fs;

const OLD: &str = "01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee"; // "old\n"
const NEW: &str = "7aa7a5359173d05b63cfd682e3c38487f3cb4f7f1d60659fe59fab1505977d4c"; // "new\n"

#[test]
fn done_changes_cases() {
    let mut failed = Vec::new();
    for (name, canonical, changed, expected) in [
        ("finished", &b"batch"[..], false, Some(vec![
            FileChange { op: RecordOp::Write, path: "write.txt".into(), destination: None,
                old_hash: Some(OLD.into()), new_hash: Some(NEW.into()) },
            FileChange { op: RecordOp::Move, path: "move.txt".into(), destination: Some("moved.txt".into()),
                old_hash: Some(OLD.into()), new_hash: None },
            FileChange { op: RecordOp::Move, path: "moved.txt".into(), destination: None,
                old_hash: None, new_hash: Some(OLD.into()) },
            FileChange { op: RecordOp::Delete, path: "delete.txt".into(), destination: None,
                old_hash: Some(OLD.into()), new_hash: None },
        ])),
        ("no record", &b"another batch"[..], false, None),
        ("changed since batch", &b"batch"[..], true, None),
    ] {
        if std::panic::catch_unwind(|| {
            let dir = ScratchDir::new();
            let root = dir.path();
            for path in ["write.txt", "move.txt", "delete.txt"] {
                fs::write(root.join(path), b"old\n").unwrap();
            }
            let items = [
                BatchItem::Write { path: "write.txt".into(), old_hash: Some(OLD.into()), bytes: b"new\n".to_vec() },
                BatchItem::Move { path: "move.txt".into(), destination: "moved.txt".into(), old_hash: Some(OLD.into()) },
                BatchItem::Delete { path: "delete.txt".into(), old_hash: Some(OLD.into()) },
            ];
            apply_batch_within(root, None, b"batch", &items).unwrap();
            if changed {
                fs::write(root.join("moved.txt"), b"changed\n").unwrap();
            }
            assert_eq!(done_changes(root, canonical).unwrap(), expected, "{name}");
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
