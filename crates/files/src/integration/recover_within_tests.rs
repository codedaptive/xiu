#![cfg(unix)]

use super::scratch_dir_tests::ScratchDir;
use crate::{recover_within, FilesError, Recovered, RecoveryAction};
use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

#[test]
fn recover_within_refuses_write_record_naming_a_destination() {
    let dir = ScratchDir::new();
    let outside = ScratchDir::new();
    let root = dir.path();
    let temp = outside.path().join(".victim.xiu-tmp-1");
    let record_file = root.join(".xiu/batches/p.json");
    fs::create_dir_all(root.join(".xiu/batches")).unwrap();
    fs::write(&record_file, r#"{"batch_id":"p","state":"pending","files":[{"op":"write","path":"f.txt","destination":"escape/victim","old_content":"6f6c640a","old_hash":"01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee","new_hash":"7aa7a5359173d05b63cfd682e3c38487f3cb4f7f1d60659fe59fab1505977d4c"}]}"#).unwrap();
    fs::write(root.join("f.txt"), b"new\n").unwrap();
    fs::write(&temp, b"outside").unwrap();
    symlink(outside.path(), root.join("escape")).unwrap();

    let report = recover_within(root, None);
    assert!(report.recovered.is_empty(), "recovered: {:?}", report.recovered);
    match report.stopped {
        Some(FilesError::Refused { path, .. }) => assert_eq!(path, PathBuf::from("f.txt")),
        other => panic!("expected Refused, got {other:?}"),
    }
    assert_eq!(fs::read(&temp).unwrap(), b"outside");
    assert!(record_file.exists());
    assert_eq!(fs::read(root.join("f.txt")).unwrap(), b"new\n");
}

#[test]
fn recover_within_refuses_pending_write_at_leaf_link_out_of_root() {
    let dir = ScratchDir::new();
    let outside = ScratchDir::new();
    let root = dir.path();
    let victim = outside.path().join("victim");
    let temp = outside.path().join(".victim.xiu-tmp-1");
    let link = root.join("lnk");
    let record_file = root.join(".xiu/batches/p.json");
    fs::create_dir_all(root.join(".xiu/batches")).unwrap();
    fs::write(&record_file, r#"{"batch_id":"p","state":"pending","files":[{"op":"write","path":"lnk","destination":null,"old_content":null,"old_hash":"01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee","new_hash":"7aa7a5359173d05b63cfd682e3c38487f3cb4f7f1d60659fe59fab1505977d4c"}]}"#).unwrap();
    fs::write(&victim, b"old\n").unwrap();
    fs::write(&temp, b"outside").unwrap();
    symlink(&victim, &link).unwrap();

    // An escaping leaf link is refused by the observe step before undo_steps can skip it, so nothing is swept or
    // undone.
    let report = recover_within(root, None);
    assert!(report.recovered.is_empty(), "recovered: {:?}", report.recovered);
    match report.stopped {
        Some(FilesError::Refused { path, .. }) => assert_eq!(path, PathBuf::from("lnk")),
        other => panic!("expected Refused, got {other:?}"),
    }
    assert_eq!(fs::read(&temp).unwrap(), b"outside");
    assert!(record_file.exists());
    assert_eq!(fs::read(&victim).unwrap(), b"old\n");
    assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
    assert_eq!(fs::read_link(&link).unwrap(), victim);
}

#[test]
fn recover_within_restores_link_and_sweeps_target_temp() {
    let dir = ScratchDir::new();
    let root = dir.path();
    let target = root.join("target.txt");
    let link = root.join("link.txt");
    let temp = root.join(".target.txt.xiu-tmp-1-0");
    let record_file = root.join(".xiu/batches/p.json");
    fs::create_dir_all(root.join(".xiu/batches")).unwrap();
    fs::write(&record_file, r#"{"batch_id":"p","state":"pending","files":[{"op":"write","path":"link.txt","destination":null,"old_content":"6f6c640a","old_hash":"01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee","new_hash":"7aa7a5359173d05b63cfd682e3c38487f3cb4f7f1d60659fe59fab1505977d4c"}]}"#).unwrap();
    fs::write(&target, b"new\n").unwrap();
    symlink(&target, &link).unwrap();
    fs::write(&temp, b"temp").unwrap();

    let report = recover_within(root, None);
    assert!(report.stopped.is_none(), "stopped: {:?}", report.stopped);
    assert_eq!(report.recovered, vec![Recovered {
        batch_id: "p".into(), action: RecoveryAction::Undone, files: vec![PathBuf::from("link.txt")],
    }]);
    assert_eq!(fs::read(&target).unwrap(), b"old\n");
    assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
    assert_eq!(fs::read_link(&link).unwrap(), target);
    assert!(!temp.exists());
    assert!(!record_file.exists());
}

#[test]
fn recover_within_refuses_xiu_link_outside_root() {
    let dir = ScratchDir::new();
    let outside = ScratchDir::new();
    let root = dir.path();
    let record_file = outside.path().join("batches/p.json");
    fs::create_dir(outside.path().join("batches")).unwrap();
    fs::write(&record_file, r#"{"batch_id":"p","state":"pending","files":[{"op":"write","path":"f.txt","destination":null,"old_content":"6f6c640a","old_hash":"01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee","new_hash":"7aa7a5359173d05b63cfd682e3c38487f3cb4f7f1d60659fe59fab1505977d4c"}]}"#).unwrap();
    fs::write(root.join("f.txt"), b"new\n").unwrap();
    symlink(outside.path(), root.join(".xiu")).unwrap();

    let report = recover_within(root, None);
    assert!(report.recovered.is_empty(), "recovered: {:?}", report.recovered);
    match report.stopped {
        Some(FilesError::Refused { path, .. }) => assert_eq!(path, PathBuf::from(".xiu/batches")),
        other => panic!("expected Refused, got {other:?}"),
    }
    assert_eq!(fs::read(root.join("f.txt")).unwrap(), b"new\n");
    assert!(record_file.exists());
}

#[test]
fn recover_within_refuses_pending_record_link_outside_root() {
    let dir = ScratchDir::new();
    let outside = ScratchDir::new();
    let root = dir.path();
    let target = outside.path().join("pending.json");
    let record = r#"{"batch_id":"p","state":"pending","files":[{"op":"write","path":"f.txt","destination":null,"old_content":"6f6c640a","old_hash":"01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee","new_hash":"7aa7a5359173d05b63cfd682e3c38487f3cb4f7f1d60659fe59fab1505977d4c"}]}"#;
    fs::create_dir_all(root.join(".xiu/batches")).unwrap();
    fs::write(root.join("f.txt"), b"new\n").unwrap();
    fs::write(&target, record).unwrap();
    let link = root.join(".xiu/batches/p.json");
    symlink(&target, &link).unwrap();

    let report = recover_within(root, None);
    match report.stopped {
        Some(FilesError::Refused { path, .. }) => assert_eq!(path, PathBuf::from(".xiu/batches/p.json")),
        other => panic!("expected Refused, got {other:?}"),
    }
    assert!(report.recovered.is_empty(), "recovered: {:?}", report.recovered);
    assert_eq!(fs::read(root.join("f.txt")).unwrap(), b"new\n");
    assert_eq!(fs::read_link(link).unwrap(), target);
    assert_eq!(fs::read_to_string(target).unwrap(), record);
}
