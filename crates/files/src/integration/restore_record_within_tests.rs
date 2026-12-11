#![cfg(unix)]

use super::scratch_dir_tests::ScratchDir;
use crate::record::{restore_record, BatchRecord, BatchState, RecordFile, RecordOp};
use crate::walls::Fence;
use crate::write::prepare_target::UNDER_A_FILE;
use crate::{undo_batch_within, FilesError};
use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

#[test]
fn restore_record_preflights_every_side() {
    let mut failed = Vec::new();
    for (name, second, walls, parent_file, expected_reason) in [
        ("folder above walls", "in/x/y/b", "in/first:in/x/y", false, None),
        ("parent is a file", "in/f/b", "in", true, Some(UNDER_A_FILE)),
    ] {
        if std::panic::catch_unwind(|| {
        let dir = ScratchDir::new();
        let root = dir.path();
        fs::create_dir(root.join("in")).unwrap();
        fs::write(root.join("in/first"), b"new\n").unwrap();
        if parent_file { fs::write(root.join("in/f"), b"parent\n").unwrap(); }
        let file = |path: &str, new_hash: Option<&str>| RecordFile {
            op: if new_hash.is_some() { RecordOp::Write } else { RecordOp::Delete },
            path: path.into(), destination: None, old_content: Some("6f6c640a".into()),
            old_hash: Some("01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee".into()),
            new_hash: new_hash.map(str::to_string), link: None,
        };
        let record = BatchRecord { batch_id: "a".into(), state: BatchState::Done, files: vec![
            file("in/first", Some("7aa7a5359173d05b63cfd682e3c38487f3cb4f7f1d60659fe59fab1505977d4c")),
            file(second, None),
        ] };
        let outcome = restore_record(root, Some(Fence { walls: Some(walls) }), &record, false);
        assert_eq!(fs::read(root.join("in/first")).unwrap(), b"new\n", "{name}");
        if parent_file {
            assert_eq!(fs::read(root.join("in/f")).unwrap(), b"parent\n", "{name}");
        } else {
            assert!(!root.join("in/x").exists(), "{name}");
        }
        assert_eq!(fs::read_dir(root.join("in")).unwrap().count(), if parent_file { 2 } else { 1 }, "{name}");
        match outcome {
            Err(FilesError::Refused { path, reason }) => {
                assert_eq!(path, PathBuf::from(second), "{name}");
                if let Some(expected) = expected_reason {
                    assert_eq!(reason, expected, "{name}");
                } else {
                    assert!(reason.starts_with("outside the zone walls: "), "{name}: {reason}");
                }
            }
            other => panic!("{name}: expected Refused, got {other:?}"),
        }
        }).is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn undo_batch_within_restore_record_leaf_link_cases() {
    let cases = ["link out of the root", "dangling link", "link inside the root"];
    let mut failed = Vec::new();
    for name in cases {
        if std::panic::catch_unwind(|| {
            let dir = ScratchDir::new();
            let outside = ScratchDir::new();
            let root = dir.path();
            let target = match name {
                "link out of the root" => outside.path().join("secret"),
                "dangling link" => outside.path().join("gone"),
                "link inside the root" => root.join("t"),
                _ => unreachable!(),
            };
            if name != "dangling link" {
                fs::write(&target, b"new\n").unwrap();
            }
            let link = root.join("lnk");
            symlink(&target, &link).unwrap();
            fs::create_dir_all(root.join(".xiu/batches")).unwrap();
            let id = "4bb24efc9641afc5ded1ca77eabb6e2fcf062d2112ccd61bd8bd6acd89180bae";
            let record = format!(r#"{{"batch_id":"{id}","state":"done","files":[{{"op":"write","path":"lnk","destination":null,"old_content":null,"old_hash":null,"new_hash":"7aa7a5359173d05b63cfd682e3c38487f3cb4f7f1d60659fe59fab1505977d4c"}}]}}"#);
            fs::write(root.join(format!(".xiu/batches/{id}.json")), record).unwrap();

            let outcome = undo_batch_within(root, None, id);
            if name == "link inside the root" {
                assert!(outcome.is_ok(), "{name}: {outcome:?}");
                assert_eq!(fs::symlink_metadata(&link).unwrap_err().kind(), std::io::ErrorKind::NotFound, "{name}");
                assert_eq!(fs::read(&target).unwrap(), b"new\n", "{name}");
            } else {
                match outcome {
                    Err(FilesError::Refused { path, .. }) => assert_eq!(path, PathBuf::from("lnk"), "{name}"),
                    other => panic!("{name}: expected Refused, got {other:?}"),
                }
                assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink(), "{name}");
                assert_eq!(fs::read_link(&link).unwrap(), target, "{name}");
                if name == "link out of the root" {
                    assert_eq!(fs::read(&target).unwrap(), b"new\n", "{name}");
                }
            }
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
