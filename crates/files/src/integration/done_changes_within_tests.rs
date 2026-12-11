use super::scratch_dir_tests::ScratchDir;
use crate::{apply_batch_within, done_changes_within, BatchItem, FileChange, FilesError, RecordOp};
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
            let id = "4bb24efc9641afc5ded1ca77eabb6e2fcf062d2112ccd61bd8bd6acd89180bae";
            let record = format!(r#"{{"batch_id":"{id}","state":"done","files":[{{"op":"write","path":"inside/missing.txt","destination":null,"old_content":null,"old_hash":null,"new_hash":"{NEW}"}},{{"op":"write","path":"{path}","destination":null,"old_content":null,"old_hash":null,"new_hash":"{NEW}"}}]}}"#);
            fs::create_dir_all(root.join(".xiu/batches")).unwrap();
            fs::write(root.join(format!(".xiu/batches/{id}.json")), record).unwrap();
            match done_changes_within(root, Some("inside"), id) {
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
    let outcome = apply_batch_within(root, Some("inside"), b"batch", &items).unwrap();
    assert_eq!(done_changes_within(root, Some("inside"), &outcome.batch_id).unwrap(), Some(vec![
        FileChange { op: RecordOp::Write, path: "inside/write.txt".into(), destination: None,
            old_hash: Some(OLD.into()), new_hash: Some(NEW.into()) },
        FileChange { op: RecordOp::Move, path: "inside/move.txt".into(), destination: Some("inside/moved.txt".into()),
            old_hash: Some(OLD.into()), new_hash: None },
        FileChange { op: RecordOp::Move, path: "inside/moved.txt".into(), destination: None,
            old_hash: None, new_hash: Some(OLD.into()) },
    ]));
}
