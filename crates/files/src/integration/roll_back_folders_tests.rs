// codechi:test zit
#![cfg(unix)]

use super::scratch_dir::ScratchDir;
use crate::write::remove_made_folders::remove_made_folders;
use crate::{apply_batch_with_stop_on, BatchItem, FilesError, RealDisk};
use std::fs;
use std::os::unix::fs::PermissionsExt;

#[test]
fn apply_batch_with_stop_on_removes_folders_after_failed_item() {
    let dir = ScratchDir::new();
    let root = dir.path();
    let ro = root.join("ro");
    fs::create_dir(&ro).unwrap();
    fs::set_permissions(&ro, fs::Permissions::from_mode(0o555)).unwrap();
    if fs::write(ro.join("probe"), b"probe").is_ok() {
        fs::remove_file(ro.join("probe")).unwrap();
        fs::set_permissions(&ro, fs::Permissions::from_mode(0o755)).unwrap();
        eprintln!("skipped as root: read-only folder is writable");
        return;
    }
    let items = [
        BatchItem::Write { path: "new/deep/a.txt".into(), old_hash: None, bytes: b"a".to_vec() },
        BatchItem::Write { path: "ro/b.txt".into(), old_hash: None, bytes: b"b".to_vec() },
    ];
    let outcome = apply_batch_with_stop_on(&RealDisk, root, None, b"rollback folders", &items, None);
    fs::set_permissions(&ro, fs::Permissions::from_mode(0o755)).unwrap();
    assert!(matches!(outcome, Err(FilesError::Disk { .. })), "{outcome:?}");
    assert!(!root.join("new").exists());
    assert!(fs::read_dir(&ro).unwrap().next().is_none());
    let batches = root.join(".xiu/batches");
    assert!(!batches.exists() || fs::read_dir(batches).unwrap()
        .all(|entry| entry.unwrap().path().extension().is_none_or(|ext| ext != "json")));
}

#[test]
fn remove_made_folders_keeps_non_empty_and_existing() {
    let dir = ScratchDir::new();
    let root = fs::canonicalize(dir.path()).unwrap();
    fs::create_dir(root.join("pre")).unwrap();
    let made = [root.join("pre/a"), root.join("pre/a/b"), root.join("pre/a/b/c")];
    for folder in &made {
        fs::create_dir(folder).unwrap();
    }
    fs::write(root.join("pre/a/foreign.txt"), b"x\n").unwrap();
    remove_made_folders(&RealDisk, &made);
    assert!(!root.join("pre/a/b/c").exists(), "pre/a/b/c remains");
    assert!(!root.join("pre/a/b").exists(), "pre/a/b remains");
    assert!(root.join("pre/a").is_dir(), "pre/a removed");
    assert_eq!(fs::read(root.join("pre/a/foreign.txt")).unwrap(), b"x\n");
}
