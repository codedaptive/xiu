// codechi:test zit
#![cfg(unix)]

use super::scratch_dir::ScratchDir;
use crate::hash::link_hash;
use crate::{apply_batch_with_stop_on, hash_bytes, undo_batch_on, BatchItem, FilesError, RealDisk};
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

#[test]
fn apply_batch_with_stop_on_outside_link_cases() {
    let mut failed = Vec::new();
    for (name, is_move, use_link_hash) in [
        ("move with link hash", true, true),
        ("delete with link hash", false, true),
        ("move with outside hash", true, false),
        ("delete with outside hash", false, false),
    ] {
        if std::panic::catch_unwind(|| {
            let dir = ScratchDir::new();
            let outside = ScratchDir::new();
            let root = dir.path();
            let target = outside.path().join("target");
            let secret = b"secret outside\n";
            fs::write(&target, secret).unwrap();
            symlink(&target, root.join("lnk")).unwrap();
            let link_hash = link_hash(&target);
            let outside_hash = hash_bytes(secret);
            let old_hash = Some(if use_link_hash { link_hash.clone() } else { outside_hash.clone() });
            let item = if is_move {
                BatchItem::Move { path: "lnk".into(), destination: "dest".into(), old_hash }
            } else {
                BatchItem::Delete { path: "lnk".into(), old_hash }
            };
            let result = apply_batch_with_stop_on(&RealDisk, root, None, b"outside link batch", &[item], None);
            if use_link_hash {
                let outcome = result.unwrap();
                assert!(!outcome.already_done, "{name}");
                assert!(fs::symlink_metadata(root.join("lnk")).is_err(), "{name}");
                if is_move {
                    assert!(fs::symlink_metadata(root.join("dest")).unwrap().file_type().is_symlink(), "{name}");
                    assert_eq!(fs::read_link(root.join("dest")).unwrap(), target, "{name}");
                }
                let record = fs::read_to_string(root.join(format!(".xiu/batches/{}.json", outcome.batch_id))).unwrap();
                let json: serde_json::Value = serde_json::from_str(&record).unwrap();
                assert_eq!(json["state"], "done", "{name}");
                assert_eq!(json["files"][0]["link"], target.to_str().unwrap(), "{name}");
                let secret_hex: String = secret.iter().map(|byte| format!("{byte:02x}")).collect();
                assert!(!record.contains(&secret_hex), "{name}");
                assert!(!record.contains(&outside_hash), "{name}");
            } else {
                match result {
                    Err(FilesError::Stale { path, expected, found }) => {
                        assert_eq!(path, PathBuf::from("lnk"), "{name}");
                        assert_eq!(expected, Some(outside_hash), "{name}");
                        assert_eq!(found, Some(link_hash), "{name}");
                    }
                    other => panic!("{name}: expected Stale, got {other:?}"),
                }
                assert_eq!(fs::read_link(root.join("lnk")).unwrap(), target, "{name}");
                assert!(fs::symlink_metadata(root.join("dest")).is_err(), "{name}");
                let records = root.join(".xiu/batches");
                assert!(!records.exists() || fs::read_dir(records).unwrap().next().is_none(), "{name}");
            }
            assert_eq!(fs::read(&target).unwrap(), secret, "{name}");
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn apply_batch_with_stop_on_move_onto_live_link() {
    let dir = ScratchDir::new();
    let root = dir.path();
    fs::write(root.join("source"), b"old\n").unwrap();
    fs::write(root.join("target"), b"target\n").unwrap();
    symlink("target", root.join("dest")).unwrap();
    let items = [BatchItem::Move {
        path: "source".into(), destination: "dest".into(),
        old_hash: Some("01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee".into()),
    }];
    let result = apply_batch_with_stop_on(&RealDisk, root, None, b"move onto link", &items, None);
    assert!(matches!(result, Err(FilesError::Exists { path, .. }) if path == Path::new("dest")));
    assert_eq!(fs::read(root.join("source")).unwrap(), b"old\n");
    assert_eq!(fs::read_link(root.join("dest")).unwrap(), Path::new("target"));
    assert_eq!(fs::read(root.join("target")).unwrap(), b"target\n");
    assert!(!root.join(".xiu").exists());
}

#[test]
fn apply_batch_with_stop_on_file_given_link_hash() {
    let dir = ScratchDir::new();
    let root = dir.path();
    let bytes = b"plain\n";
    fs::write(root.join("f"), bytes).unwrap();
    let expected = link_hash(Path::new("plain\n"));
    let result = apply_batch_with_stop_on(&RealDisk, root, None, b"delete file", &[BatchItem::Delete {
        path: "f".into(), old_hash: Some(expected.clone()),
    }], None);
    match result {
        Err(FilesError::Stale { path, expected: actual, found }) => {
            assert_eq!(path, Path::new("f"));
            assert_eq!(actual, Some(expected));
            assert_eq!(found, Some(hash_bytes(bytes)));
        }
        other => panic!("expected Stale, got {other:?}"),
    }
    assert_eq!(fs::read(root.join("f")).unwrap(), bytes);
    let records = root.join(".xiu/batches");
    assert!(!records.exists() || fs::read_dir(records).unwrap().next().is_none());
}

#[test]
fn undo_batch_on_link_replaced_by_file() {
    let dir = ScratchDir::new();
    let root = dir.path();
    fs::write(root.join("target.txt"), b"target bytes").unwrap();
    symlink("target.txt", root.join("lnk")).unwrap();
    let items = [BatchItem::Delete { path: "lnk".into(), old_hash: Some(link_hash(Path::new("target.txt"))) }];
    let outcome = apply_batch_with_stop_on(&RealDisk, root, None, b"delete link batch", &items, None).unwrap();
    fs::write(root.join("lnk"), b"target.txt").unwrap();

    let result = undo_batch_on(&RealDisk, root, None, &outcome.batch_id);
    assert!(matches!(result, Err(FilesError::Stale { path, .. }) if path == Path::new("lnk")));
    assert!(fs::symlink_metadata(root.join("lnk")).unwrap().file_type().is_file());
    assert_eq!(fs::read(root.join("lnk")).unwrap(), b"target.txt");
}

#[test]
fn apply_batch_with_stop_on_moved_link_replaced_by_file() {
    let dir = ScratchDir::new();
    let root = dir.path();
    fs::write(root.join("target.txt"), b"target bytes").unwrap();
    symlink("target.txt", root.join("lnk")).unwrap();
    let items = [BatchItem::Move {
        path: "lnk".into(), destination: "dest".into(), old_hash: Some(link_hash(Path::new("target.txt"))),
    }];
    let outcome = apply_batch_with_stop_on(&RealDisk, root, None, b"move link batch", &items, None).unwrap();
    assert!(!outcome.already_done);
    fs::remove_file(root.join("dest")).unwrap();
    fs::write(root.join("dest"), b"target.txt").unwrap();

    let result = apply_batch_with_stop_on(&RealDisk, root, None, b"move link batch", &items, None);
    assert!(matches!(result, Err(FilesError::Stale { path, found: None, .. }) if path == Path::new("lnk")));
    assert!(fs::symlink_metadata(root.join("lnk")).is_err());
    assert!(fs::symlink_metadata(root.join("dest")).unwrap().file_type().is_file());
    assert_eq!(fs::read(root.join("dest")).unwrap(), b"target.txt");
}
