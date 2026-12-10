//! undo_batch: stale files and invalid record paths leave the record untouched; unknown ids name a relative record.

use super::scratch_dir_tests::ScratchDir;
use crate::batch::undo_batch;
use crate::FilesError;
use std::fs;
use std::path::PathBuf;

const ID: &str = "4bb24efc9641afc5ded1ca77eabb6e2fcf062d2112ccd61bd8bd6acd89180bae";
const OLD: &str = "01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee"; // "old\n"
const NEW: &str = "7aa7a5359173d05b63cfd682e3c38487f3cb4f7f1d60659fe59fab1505977d4c"; // "new\n"
const OTHER: &str = "7e4fa2eb8c7ac089739d5defc4489fad68a100d92082ca35c6b40a4524821f87"; // "other\n"

#[test]
fn undo_batch_cases() {
    let dir = ScratchDir::new();
    fs::create_dir_all(dir.path().join(".xiu/batches")).unwrap();
    let file = |path: &str| {
        format!(
            r#"{{"op":"write","path":"{path}","destination":null,"old_content":"6f6c640a","old_hash":"{OLD}","new_hash":"{NEW}"}}"#
        )
    };
    let record = format!(r#"{{"batch_id":"{ID}","state":"done","files":[{},{}]}}"#, file("a.txt"), file("b.txt"));
    fs::write(dir.path().join(format!(".xiu/batches/{ID}.json")), &record).unwrap();
    fs::write(dir.path().join("a.txt"), "new\n").unwrap();
    fs::write(dir.path().join("b.txt"), "other\n").unwrap();
    match undo_batch(dir.path(), ID) {
        Err(FilesError::Stale { path, expected, found }) => {
            assert_eq!((path, expected, found), (PathBuf::from("b.txt"), Some(NEW.to_string()), Some(OTHER.to_string())));
        }
        other => panic!("expected stale, got {other:?}"),
    }
    assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), "new\n");
    assert_eq!(fs::read_to_string(dir.path().join(format!(".xiu/batches/{ID}.json"))).unwrap(), record);
}

#[test]
fn undo_batch_invalid_record_path_cases() {
    let mut failed = Vec::new();
    for name in ["parent path", "absolute destination"] {
        if std::panic::catch_unwind(|| {
            let dir = ScratchDir::new();
            let outside = ScratchDir::new();
            let root = dir.path().join("root");
            fs::create_dir_all(root.join(".xiu/batches")).unwrap();
            let absolute = outside.path().join("x.txt");
            let (op, path, destination, offending) = match name {
                "parent path" => ("write", PathBuf::from("../x.txt"), None, PathBuf::from("../x.txt")),
                "absolute destination" => ("move", PathBuf::from("a.txt"), Some(absolute.clone()), absolute.clone()),
                _ => unreachable!(),
            };
            let record = serde_json::to_vec(&serde_json::json!({
                "batch_id": ID, "state": "done", "files": [{
                    "op": op, "path": path, "destination": destination, "old_content": "6f6c640a",
                    "old_hash": OLD, "new_hash": null
                }]
            })).unwrap();
            let record_file = root.join(format!(".xiu/batches/{ID}.json"));
            fs::write(&record_file, &record).unwrap();
            let outcome = undo_batch(&root, ID);
            assert_eq!(fs::read(&record_file).ok().as_deref(), Some(record.as_slice()), "{name}: record changed");
            assert!(!dir.path().join("x.txt").exists(), "{name}: parent target written");
            assert!(!absolute.exists(), "{name}: absolute target written");
            match outcome {
                Err(FilesError::Refused { path, .. }) => assert_eq!(path, offending, "{name}"),
                other => panic!("{name}: expected refused, got {other:?}"),
            }
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn undo_batch_unknown_id_path() {
    let dir = ScratchDir::new();
    match undo_batch(dir.path(), ID) {
        Err(FilesError::Refused { path, .. }) => assert_eq!(path, PathBuf::from(format!(".xiu/batches/{ID}.json"))),
        other => panic!("expected refused, got {other:?}"),
    }
}
