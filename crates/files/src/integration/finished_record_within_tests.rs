// codechi:test zit
#![cfg(unix)]

use super::scratch_dir::ScratchDir;
use crate::{apply_batch_with_stop_on, BatchItem, FilesError, RealDisk};
use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;

#[test]
fn apply_batch_with_stop_on_finished_record_leaf_link_cases() {
    let cases = ["link out of the root", "dangling link", "link inside the root", "link outside walls"];
    let mut failed = Vec::new();
    for name in cases {
        if std::panic::catch_unwind(|| {
            let dir = ScratchDir::new();
            let outside = ScratchDir::new();
            let root = dir.path();
            let target = match name {
                "link out of the root" => outside.path().join("secret"),
                "dangling link" => outside.path().join("gone"),
                "link inside the root" | "link outside walls" => root.join("t"),
                _ => unreachable!(),
            };
            if name != "dangling link" {
                fs::write(&target, b"new\n").unwrap();
            }
            symlink(&target, root.join("lnk")).unwrap();
            fs::create_dir_all(root.join(".xiu/batches")).unwrap();
            let id = crate::hash_bytes(b"batch");
            let record_file = root.join(format!(".xiu/batches/{id}.json"));
            let record = format!(r#"{{"batch_id":"{id}","state":"done","files":[{{"op":"write","path":"lnk","destination":null,"old_content":null,"old_hash":null,"new_hash":"7aa7a5359173d05b63cfd682e3c38487f3cb4f7f1d60659fe59fab1505977d4c"}}]}}"#);
            fs::write(&record_file, &record).unwrap();
            let items = [BatchItem::Write { path: "f.txt".into(), old_hash: None, bytes: b"new\n".to_vec() }];

            let walls = (name == "link outside walls").then_some("f.txt:lnk");
            if name == "link inside the root" {
                let plan = crate::plan_batch_on(&RealDisk, root, walls, b"batch", &items).unwrap();
                assert!(plan.already_done);
                assert_eq!(plan.files[0].path, PathBuf::from("f.txt"));
                assert!(!root.join("f.txt").exists());
            }
            let outcome = apply_batch_with_stop_on(&RealDisk, root, walls, b"batch", &items, None);
            if name == "link inside the root" {
                let repeat = outcome.unwrap();
                assert!(repeat.already_done, "{name}");
                assert_eq!(repeat.files[0].path, PathBuf::from("f.txt"));
            } else {
                match outcome {
                    Err(FilesError::Refused { path, .. }) => assert_eq!(path, PathBuf::from("lnk"), "{name}"),
                    other => panic!("{name}: expected Refused, got {other:?}"),
                }
                assert_eq!(fs::read(&record_file).unwrap(), record.as_bytes(), "{name}");
                if name == "link out of the root" {
                    assert_eq!(fs::read(&target).unwrap(), b"new\n", "{name}");
                }
            }
            assert!(!root.join("f.txt").exists(), "{name}");
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
