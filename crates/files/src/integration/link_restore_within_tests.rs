// codechi:test zit
#![cfg(unix)]

use super::scratch_dir::ScratchDir;
use crate::hash::link_hash;
use crate::{apply_batch_with_stop_on, recover_on, undo_batch_on, BatchItem, RealDisk, Recovered, RecoveryAction};
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

#[test]
fn link_batch_within_cases() {
    for name in ["delete undo", "dangling delete undo", "move", "move undo", "move repeat"] {
        let dir = ScratchDir::new();
        let outside = ScratchDir::new();
        let root = dir.path();
        let target = outside.path().join("target");
        if name != "dangling delete undo" { fs::write(&target, b"outside bytes").unwrap(); }
        let source = root.join("link");
        let dest = root.join("dest");
        symlink(&target, &source).unwrap();
        let hash = Some(link_hash(&target));
        let item = if name.starts_with("move") {
            BatchItem::Move { path: "link".into(), destination: "dest".into(), old_hash: hash }
        } else {
            BatchItem::Delete { path: "link".into(), old_hash: hash }
        };
        let items = [item];
        let outcome = apply_batch_with_stop_on(&RealDisk, root, None, b"link batch", &items, None).unwrap();
        assert!(!outcome.already_done, "{name}");
        assert!(fs::symlink_metadata(&source).is_err(), "{name}");
        if name.starts_with("move") {
            assert_link(&dest, &target);
        }
        if name == "move repeat" {
            let changes = crate::done_changes_on(&RealDisk, root, None, &outcome.batch_id).unwrap().unwrap();
            assert_eq!(changes.len(), 2);
            assert_eq!(changes[1].path, Path::new("dest"));
            assert!(apply_batch_with_stop_on(&RealDisk, root, None, b"link batch", &items, None).unwrap().already_done);
            assert!(fs::symlink_metadata(&source).is_err());
            assert_link(&dest, &target);
        }
        if name.ends_with("undo") {
            undo_batch_on(&RealDisk, root, None, &outcome.batch_id).unwrap();
            assert_link(&source, &target);
            assert!(fs::symlink_metadata(&dest).is_err());
        }
        if name != "dangling delete undo" { assert_eq!(fs::read(&target).unwrap(), b"outside bytes", "{name}"); }
    }
}

#[test]
fn recover_within_deleted_link() {
    let dir = ScratchDir::new();
    let outside = ScratchDir::new();
    let root = dir.path();
    let target = outside.path().join("target");
    fs::write(&target, b"outside bytes").unwrap();
    let record = root.join(".xiu/batches/p.json");
    fs::create_dir_all(record.parent().unwrap()).unwrap();
    let json = serde_json::json!({"batch_id":"p", "state":"pending", "files":[{
        "op":"delete", "path":"link", "destination":null, "old_content":null,
        "old_hash":link_hash(&target), "new_hash":null, "link":target
    }]});
    fs::write(&record, serde_json::to_vec(&json).unwrap()).unwrap();
    let report = recover_on(&RealDisk, root, None);
    assert!(report.stopped.is_none(), "{:?}", report.stopped);
    assert_eq!(report.recovered, vec![Recovered { batch_id: "p".into(), action: RecoveryAction::Undone, files: vec![PathBuf::from("link")] }]);
    assert_link(&root.join("link"), &target);
    assert_eq!(fs::read(&target).unwrap(), b"outside bytes");
    assert!(!record.exists());
}

fn assert_link(path: &Path, text: &Path) {
    let kind = fs::symlink_metadata(path).unwrap().file_type();
    assert!(kind.is_symlink());
    assert!(!kind.is_file());
    assert_eq!(fs::read_link(path).unwrap(), text);
}
