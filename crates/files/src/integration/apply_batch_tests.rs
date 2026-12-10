//! apply_batch: disk failure rolls back, and invalid paths are refused before any writes or record creation.
#![cfg(unix)]

use super::scratch_dir_tests::ScratchDir;
use crate::batch::{apply_batch, BatchItem};
use crate::FilesError;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

const OLD: &str = "01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee"; // "old\n"

#[test]
fn apply_batch_cases() {
    let dir = ScratchDir::new();
    let root = dir.path();
    fs::write(root.join("a.txt"), "old\n").unwrap();
    fs::create_dir(root.join("locked")).unwrap();
    fs::write(root.join("locked/b.txt"), "old\n").unwrap();
    // The folder can be read, so every check passes, but no temp file can be made in it to write b.txt.
    fs::set_permissions(root.join("locked"), fs::Permissions::from_mode(0o555)).unwrap();
    let items = [
        BatchItem::Write { path: "a.txt".into(), old_hash: Some(OLD.into()), bytes: b"new\n".to_vec() },
        BatchItem::Write { path: "locked/b.txt".into(), old_hash: Some(OLD.into()), bytes: b"new\n".to_vec() },
    ];
    let outcome = apply_batch(root, b"batch", &items);
    fs::set_permissions(root.join("locked"), fs::Permissions::from_mode(0o755)).unwrap();
    match outcome {
        Err(FilesError::Disk { path, action: "write", .. }) => assert_eq!(path, PathBuf::from("locked/b.txt")),
        other => panic!("expected a disk write error, got {other:?}"),
    }
    assert_eq!(fs::read_to_string(root.join("a.txt")).unwrap(), "old\n");
    assert_eq!(fs::read_to_string(root.join("locked/b.txt")).unwrap(), "old\n");
    assert_eq!(fs::read_dir(root.join(".xiu/batches")).unwrap().count(), 0);
}

#[test]
fn apply_batch_path_cases() {
    let mut failed = Vec::new();
    for name in ["absolute write", "parent write", "empty write", "parent move", "absolute move", "dot write"] {
        if std::panic::catch_unwind(|| {
            let dir = ScratchDir::new();
            let outside = ScratchDir::new();
            let root = dir.path().join("root");
            fs::create_dir(&root).unwrap();
            fs::write(root.join("a.txt"), "old\n").unwrap();
            let unique = format!("{}-escape.txt", dir.path().file_name().unwrap().to_string_lossy());
            let parent_path = PathBuf::from("..").join(&unique);
            let absolute_path = outside.path().join("escape.txt");
            let (item, offending) = match name {
                "absolute write" => (BatchItem::Write { path: absolute_path.clone(), old_hash: None, bytes: b"new\n".to_vec() }, absolute_path.clone()),
                "parent write" => (BatchItem::Write { path: parent_path.clone(), old_hash: None, bytes: b"new\n".to_vec() }, parent_path.clone()),
                "empty write" => (BatchItem::Write { path: PathBuf::new(), old_hash: None, bytes: b"new\n".to_vec() }, PathBuf::new()),
                "parent move" => (BatchItem::Move { path: "a.txt".into(), destination: parent_path.clone(), old_hash: Some(OLD.into()) }, parent_path.clone()),
                "absolute move" => (BatchItem::Move { path: "a.txt".into(), destination: absolute_path.clone(), old_hash: Some(OLD.into()) }, absolute_path.clone()),
                "dot write" => (BatchItem::Write { path: "./c.txt".into(), old_hash: None, bytes: b"new\n".to_vec() }, PathBuf::from("./c.txt")),
                _ => unreachable!(),
            };
            let outcome = apply_batch(&root, b"path cases", &[item]);
            assert!(!dir.path().join(&unique).exists(), "{name}: parent target written");
            assert!(!absolute_path.exists(), "{name}: absolute target written");
            assert_eq!(fs::read(root.join("a.txt")).unwrap(), b"old\n", "{name}: source changed");
            if name == "dot write" {
                assert!(outcome.is_ok(), "{name}: {outcome:?}");
                assert_eq!(fs::read(root.join("c.txt")).unwrap(), b"new\n", "{name}");
            } else {
                match outcome {
                    Err(FilesError::Refused { path, .. }) => assert_eq!(path, offending, "{name}"),
                    other => panic!("{name}: expected refused, got {other:?}"),
                }
                let batches = root.join(".xiu/batches");
                assert!(!batches.exists() || fs::read_dir(batches).unwrap().next().is_none(), "{name}: record created");
            }
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
