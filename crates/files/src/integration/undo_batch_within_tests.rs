// codechi:test zit

use super::scratch_dir::ScratchDir;
use crate::{undo_batch_on, FilesError, RealDisk};
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::symlink;
use std::path::PathBuf;

const ID: &str = "4bb24efc9641afc5ded1ca77eabb6e2fcf062d2112ccd61bd8bd6acd89180bae";
const OLD: &str = "01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee"; // "old\n"
const NEW: &str = "7aa7a5359173d05b63cfd682e3c38487f3cb4f7f1d60659fe59fab1505977d4c"; // "new\n"
const OTHER: &str = "7e4fa2eb8c7ac089739d5defc4489fad68a100d92082ca35c6b40a4524821f87"; // "other\n"

#[test]
fn undo_batch_within_cases() {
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
    match undo_batch_on(&RealDisk, dir.path(), None, ID) {
        Err(FilesError::Stale { path, expected, found }) => {
            assert_eq!((path, expected, found), (PathBuf::from("b.txt"), Some(NEW.to_string()), Some(OTHER.to_string())));
        }
        other => panic!("expected stale, got {other:?}"),
    }
    assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), "new\n");
    assert_eq!(fs::read_to_string(dir.path().join(format!(".xiu/batches/{ID}.json"))).unwrap(), record);
}

#[test]
fn undo_batch_within_invalid_record_path_cases() {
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
            let outcome = undo_batch_on(&RealDisk, &root, None, ID);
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
fn undo_batch_within_unknown_id_path() {
    let dir = ScratchDir::new();
    match undo_batch_on(&RealDisk, dir.path(), None, ID) {
        Err(FilesError::Refused { path, .. }) => assert_eq!(path, PathBuf::from(format!(".xiu/batches/{ID}.json"))),
        other => panic!("expected refused, got {other:?}"),
    }
}

#[cfg(unix)]
#[test]
fn undo_batch_within_refuses_done_record_behind_xiu_link() {
    let dir = ScratchDir::new();
    let outside = ScratchDir::new();
    let root = dir.path();
    let id = "4bb24efc9641afc5ded1ca77eabb6e2fcf062d2112ccd61bd8bd6acd89180bae";
    let record = format!(r#"{{"batch_id":"{id}","state":"done","files":[{{"op":"write","path":"in/x","destination":null,"old_content":"6f6c640a","old_hash":"01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee","new_hash":"7aa7a5359173d05b63cfd682e3c38487f3cb4f7f1d60659fe59fab1505977d4c"}}]}}"#);
    fs::create_dir(root.join("in")).unwrap();
    fs::write(root.join("in/x"), b"new\n").unwrap();
    fs::create_dir(outside.path().join("batches")).unwrap();
    let record_file = outside.path().join(format!("batches/{id}.json"));
    fs::write(&record_file, &record).unwrap();
    symlink(outside.path(), root.join(".xiu")).unwrap();

    let outcome = undo_batch_on(&RealDisk, root, None, id);
    assert!(matches!(outcome, Err(FilesError::Refused { .. })), "{outcome:?}");
    assert_eq!(fs::read(root.join("in/x")).unwrap(), b"new\n");
    assert_eq!(fs::read_link(root.join(".xiu")).unwrap(), outside.path());
    assert_eq!(fs::read_dir(root).unwrap().count(), 2);
    assert_eq!(fs::read_dir(root.join("in")).unwrap().count(), 1);
    assert_eq!(fs::read_dir(outside.path()).unwrap().count(), 1);
    assert_eq!(fs::read_dir(outside.path().join("batches")).unwrap().count(), 1);
    assert_eq!(fs::read_to_string(record_file).unwrap(), record);
}

#[cfg(not(unix))]
#[test]
fn undo_refuses_link_restoration() {
    let dir = ScratchDir::new();
    let root = dir.path();
    let record = root.join(format!(".xiu/batches/{ID}.json"));
    fs::create_dir_all(root.join(".xiu/batches")).unwrap();
    fs::write(root.join("first"), b"new\n").unwrap();
    let json = serde_json::json!({"batch_id":ID, "state":"done", "files":[
        {"op":"write", "path":"first", "destination":null, "old_content":"6f6c640a", "old_hash":OLD, "new_hash":NEW},
        {"op":"delete", "path":"link", "destination":null, "old_content":null,
         "old_hash":crate::link_hash(std::path::Path::new("target")), "new_hash":null, "link":"target"}
    ]});
    let saved = serde_json::to_vec(&json).unwrap();
    fs::write(&record, &saved).unwrap();
    fn plan(
        root: &std::path::Path,
        walls: Option<&str>,
        id: &str,
    ) -> Result<crate::BatchOutcome, FilesError> {
        crate::plan_undo_on(&crate::RealDisk, root, walls, id)
    }
    fn undo(
        root: &std::path::Path,
        walls: Option<&str>,
        id: &str,
    ) -> Result<crate::BatchOutcome, FilesError> {
        crate::undo_batch_on(&crate::RealDisk, root, walls, id)
    }
    let calls: [fn(&std::path::Path, Option<&str>, &str) -> Result<crate::BatchOutcome, FilesError>; 2] =
        [plan, undo];
    for (name, call) in ["plan", "undo"].into_iter().zip(calls) {
        let result = call(root, None, ID);
        assert!(matches!(result, Err(FilesError::Refused { path, .. }) if path == std::path::Path::new("link")), "{name}");
        assert_eq!(fs::read(root.join("first")).unwrap(), b"new\n", "{name}");
        assert_eq!(fs::symlink_metadata(root.join("link")).unwrap_err().kind(), std::io::ErrorKind::NotFound, "{name}");
        assert_eq!(fs::read(&record).unwrap(), saved, "{name}");
    }
}
