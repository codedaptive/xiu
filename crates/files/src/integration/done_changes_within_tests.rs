// codechi:test zit
use super::scratch_dir::ScratchDir;
use crate::{apply_batch_with_stop_on, done_changes_on, BatchItem, FileChange, FilesError, RealDisk, RecordOp};
use std::fs;
use std::path::Path;

const OLD: &str = "01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee";
const NEW: &str = "7aa7a5359173d05b63cfd682e3c38487f3cb4f7f1d60659fe59fab1505977d4c";

#[test]
fn done_changes_within_refused_cases() {
    let mut failed = Vec::new();
    for (name, path) in [
        ("outside walls", "outside/a.txt"),
        #[cfg(unix)]
        ("outward folder link", "inside/escape/a.txt"),
        #[cfg(unix)]
        ("dangling link", "inside/dangling"),
    ] {
        if std::panic::catch_unwind(|| {
            let dir = ScratchDir::new();
            let outside = ScratchDir::new();
            let root = dir.path();
            fs::create_dir(root.join("inside")).unwrap();
            fs::create_dir(root.join("outside")).unwrap();
            fs::write(root.join("outside/a.txt"), b"new\n").unwrap();
            fs::write(outside.path().join("a.txt"), b"new\n").unwrap();
            #[cfg(unix)]
            std::os::unix::fs::symlink(outside.path(), root.join("inside/escape")).unwrap();
            #[cfg(unix)]
            std::os::unix::fs::symlink("missing", root.join("inside/dangling")).unwrap();
            let id = "4bb24efc9641afc5ded1ca77eabb6e2fcf062d2112ccd61bd8bd6acd89180bae";
            let record = format!(r#"{{"batch_id":"{id}","state":"done","files":[{{"op":"write","path":"inside/missing.txt","destination":null,"old_content":null,"old_hash":null,"new_hash":"{NEW}"}},{{"op":"write","path":"{path}","destination":null,"old_content":null,"old_hash":null,"new_hash":"{NEW}"}}]}}"#);
            fs::create_dir_all(root.join(".xiu/batches")).unwrap();
            fs::write(root.join(format!(".xiu/batches/{id}.json")), record).unwrap();
            match done_changes_on(&RealDisk, root, Some("inside"), id) {
                Err(FilesError::Refused { path: refused, .. }) => assert_eq!(refused, Path::new(path), "{name}"),
                other => panic!("{name}: expected Refused, got {other:?}"),
            }
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn done_changes_within_applied_batch() {
    let dir = ScratchDir::new();
    let root = dir.path();
    fs::create_dir(root.join("inside")).unwrap();
    fs::write(root.join("inside/write.txt"), b"old\n").unwrap();
    fs::write(root.join("inside/move.txt"), b"old\n").unwrap();
    let items = [
        BatchItem::Write { path: "inside/write.txt".into(), old_hash: Some(OLD.into()), bytes: b"new\n".to_vec() },
        BatchItem::Move { path: "inside/move.txt".into(), destination: "inside/moved.txt".into(), old_hash: Some(OLD.into()) },
    ];
    let outcome = apply_batch_with_stop_on(&RealDisk, root, Some("inside"), b"batch", &items, None).unwrap();
    assert_eq!(done_changes_on(&RealDisk, root, Some("inside"), &outcome.batch_id).unwrap(), Some(vec![
        FileChange { op: RecordOp::Write, path: "inside/write.txt".into(), destination: None,
            old_hash: Some(OLD.into()), new_hash: Some(NEW.into()) },
        FileChange { op: RecordOp::Move, path: "inside/move.txt".into(), destination: Some("inside/moved.txt".into()),
            old_hash: Some(OLD.into()), new_hash: None },
        FileChange { op: RecordOp::Move, path: "inside/moved.txt".into(), destination: None,
            old_hash: None, new_hash: Some(OLD.into()) },
    ]));
}

#[test]
fn done_changes_within_cases() {
    let mut failed = Vec::new();
    for (name, query_id, changed, expected) in [
        ("finished", None, false, Some(vec![
            FileChange { op: RecordOp::Write, path: "write.txt".into(), destination: None,
                old_hash: Some(OLD.into()), new_hash: Some(NEW.into()) },
            FileChange { op: RecordOp::Move, path: "move.txt".into(), destination: Some("moved.txt".into()),
                old_hash: Some(OLD.into()), new_hash: None },
            FileChange { op: RecordOp::Move, path: "moved.txt".into(), destination: None,
                old_hash: None, new_hash: Some(OLD.into()) },
            FileChange { op: RecordOp::Delete, path: "delete.txt".into(), destination: None,
                old_hash: Some(OLD.into()), new_hash: None },
        ])),
        ("no record", Some(crate::hash_bytes(b"another batch")), false, None),
        ("changed since batch", None, true, None),
        ("pending", None, false, None),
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
            let outcome = apply_batch_with_stop_on(&RealDisk, root, None, b"batch", &items, None).unwrap();
            if changed {
                fs::write(root.join("moved.txt"), b"changed\n").unwrap();
            }
            let id = query_id.unwrap_or(outcome.batch_id);
            if name == "pending" {
                let record = root.join(format!(".xiu/batches/{id}.json"));
                let mut json: serde_json::Value = serde_json::from_slice(&fs::read(&record).unwrap()).unwrap();
                json["state"] = "pending".into();
                fs::write(record, serde_json::to_vec(&json).unwrap()).unwrap();
            }
            assert_eq!(done_changes_on(&RealDisk, root, None, &id).unwrap(), expected, "{name}");
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
