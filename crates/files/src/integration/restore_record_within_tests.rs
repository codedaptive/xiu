#![cfg(unix)]

use super::scratch_dir_tests::ScratchDir;
use crate::{undo_batch_within, FilesError};
use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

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
