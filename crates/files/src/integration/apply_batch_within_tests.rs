use super::scratch_dir_tests::ScratchDir;
use crate::write::prepare_target::UNDER_A_FILE;
use crate::{apply_batch_within, plan_batch_within, BatchItem, FilesError};
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::symlink;
use std::path::PathBuf;

const OLD: &str = "01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee"; // "old\n"

#[test]
fn apply_batch_within_cases() {
    let cases = [
        ("two writes across walls", None),
        (".xiu outside walls", None),
        #[cfg(unix)]
        (".xiu link outside root", None),
        #[cfg(unix)]
        ("done record behind .xiu link", None),
        #[cfg(unix)]
        ("dangling .xiu link", None),
        #[cfg(unix)]
        ("write through link inside root", None),
        #[cfg(unix)]
        ("write through link outside root", None),
        ("move destination outside walls", None),
        ("write folder above walls", Some(("in/x/y/b", None))),
        ("move destination folder above walls", Some(("in/x/y/b", None))),
        #[cfg(unix)]
        ("link move destination folder above walls", Some(("in/x/y/b", None))),
        ("write under file", Some(("in/f/x", Some(UNDER_A_FILE)))),
        ("delete under file", Some(("in/f/x", Some(UNDER_A_FILE)))),
        ("move under file", Some(("in/f/x", Some(UNDER_A_FILE)))),
    ];
    let mut failed = Vec::new();
    for (name, plan_first) in cases {
        if std::panic::catch_unwind(|| {
            let dir = ScratchDir::new();
            let root = dir.path();
            fs::create_dir(root.join("in")).unwrap();
            fs::create_dir(root.join("out")).unwrap();
            #[cfg(unix)]
            let outside = ScratchDir::new();
            let (walls, items) = match name {
                "two writes across walls" => (Some("in"), vec![
                    BatchItem::Write { path: "in/x".into(), old_hash: None, bytes: b"new\n".to_vec() },
                    BatchItem::Write { path: "out/x".into(), old_hash: None, bytes: b"new\n".to_vec() },
                ]),
                ".xiu outside walls" => (Some("in"), vec![BatchItem::Write {
                    path: "in/x".into(), old_hash: None, bytes: b"new\n".to_vec(),
                }]),
                #[cfg(unix)]
                ".xiu link outside root" | "dangling .xiu link" => {
                    let target = if name == ".xiu link outside root" { outside.path().to_path_buf() } else { outside.path().join("gone") };
                    symlink(target, root.join(".xiu")).unwrap();
                    (None, vec![BatchItem::Write {
                        path: "in/x".into(), old_hash: None, bytes: b"new\n".to_vec(),
                    }])
                }
                #[cfg(unix)]
                "done record behind .xiu link" => {
                    let id = crate::hash_bytes(b"batch");
                    fs::create_dir(outside.path().join("batches")).unwrap();
                    fs::write(outside.path().join(format!("batches/{id}.json")), format!(
                        r#"{{"batch_id":"{id}","state":"done","files":[{{"op":"write","path":"in/x","destination":null,"old_content":null,"old_hash":null,"new_hash":"7aa7a5359173d05b63cfd682e3c38487f3cb4f7f1d60659fe59fab1505977d4c"}}]}}"#
                    )).unwrap();
                    fs::write(root.join("in/x"), b"new\n").unwrap();
                    symlink(outside.path(), root.join(".xiu")).unwrap();
                    (None, vec![BatchItem::Write {
                        path: "in/x".into(), old_hash: None, bytes: b"new\n".to_vec(),
                    }])
                }
                #[cfg(unix)]
                "write through link inside root" | "write through link outside root" => {
                    let target = if name == "write through link inside root" {
                        root.join("in/target")
                    } else {
                        outside.path().join("target")
                    };
                    fs::write(&target, b"old\n").unwrap();
                    symlink(&target, root.join("in/link")).unwrap();
                    (None, vec![BatchItem::Write {
                        path: "in/link".into(), old_hash: Some(OLD.into()), bytes: b"new\n".to_vec(),
                    }])
                }
                "move destination outside walls" => {
                    fs::write(root.join("in/source"), b"old\n").unwrap();
                    (Some("in"), vec![BatchItem::Move {
                        path: "in/source".into(), destination: "out/x".into(), old_hash: Some(OLD.into()),
                    }])
                }
                "write folder above walls" => (Some("in/x/y:src"), vec![BatchItem::Write {
                    path: "in/x/y/b".into(), old_hash: None, bytes: b"new\n".to_vec(),
                }]),
                "write under file" | "delete under file" | "move under file" => {
                    fs::write(root.join("in/f"), b"parent\n").unwrap();
                    let item = match name {
                        "write under file" => BatchItem::Write { path: "in/f/x".into(), old_hash: None, bytes: b"new\n".to_vec() },
                        "delete under file" => BatchItem::Delete { path: "in/f/x".into(), old_hash: Some(OLD.into()) },
                        _ => {
                            fs::write(root.join("in/source"), b"old\n").unwrap();
                            BatchItem::Move { path: "in/source".into(), destination: "in/f/x".into(), old_hash: Some(OLD.into()) }
                        }
                    };
                    (Some("in"), vec![item])
                }
                "move destination folder above walls" => {
                    fs::create_dir(root.join("src")).unwrap();
                    fs::write(root.join("src/a"), b"old\n").unwrap();
                    (Some("in/x/y:src"), vec![BatchItem::Move {
                        path: "src/a".into(), destination: "in/x/y/b".into(), old_hash: Some(OLD.into()),
                    }])
                }
                #[cfg(unix)]
                "link move destination folder above walls" => {
                    fs::create_dir(root.join("src")).unwrap();
                    fs::write(outside.path().join("target"), b"secret\n").unwrap();
                    symlink(outside.path().join("target"), root.join("src/lnk")).unwrap();
                    (Some("in/x/y:src"), vec![BatchItem::Move {
                        path: "src/lnk".into(), destination: "in/x/y/b".into(),
                        old_hash: Some(crate::link_hash(&outside.path().join("target"))),
                    }])
                }
                _ => unreachable!(),
            };
            #[cfg(unix)]
            let record_before = if name == "done record behind .xiu link" {
                Some(fs::read(outside.path().join(format!("batches/{}.json", crate::hash_bytes(b"batch")))).unwrap())
            } else {
                None
            };
            let planned = plan_first.map(|_| plan_batch_within(root, walls, b"batch", &items));
            let outcome = apply_batch_within(root, walls, b"batch", &items);
            if let Some((expected_path, expected_reason)) = plan_first {
                let (plan_path, plan_reason) = match planned.unwrap() {
                    Err(FilesError::Refused { path, reason }) => (path, reason),
                    other => panic!("{name}: expected plan Refused, got {other:?}"),
                };
                let (apply_path, apply_reason) = match &outcome {
                    Err(FilesError::Refused { path, reason }) => (path, reason),
                    other => panic!("{name}: expected apply Refused, got {other:?}"),
                };
                assert_eq!(plan_path, PathBuf::from(expected_path), "{name}");
                assert_eq!(apply_path, &plan_path, "{name}");
                assert_eq!(apply_reason, &plan_reason, "{name}");
                if let Some(reason) = expected_reason {
                    assert_eq!(plan_reason, reason, "{name}");
                    assert_eq!(fs::read(root.join("in/f")).unwrap(), b"parent\n", "{name}");
                    if name == "move under file" {
                        assert_eq!(fs::read(root.join("in/source")).unwrap(), b"old\n", "{name}");
                    }
                } else {
                    assert!(plan_reason.starts_with("outside the zone walls: "), "{name}: {plan_reason}");
                    assert!(!root.join("in/x").exists(), "{name}");
                    if name == "move destination folder above walls" {
                        assert_eq!(fs::read(root.join("src/a")).unwrap(), b"old\n", "{name}");
                    }
                    #[cfg(unix)]
                    if name == "link move destination folder above walls" {
                        assert_eq!(fs::read_link(root.join("src/lnk")).unwrap(), outside.path().join("target"), "{name}");
                        assert_eq!(fs::read(outside.path().join("target")).unwrap(), b"secret\n", "{name}");
                    }
                }
                let batches = root.join(".xiu/batches");
                assert!(!batches.exists() || fs::read_dir(batches).unwrap().next().is_none(), "{name}");
                return;
            }
            match name {
                "two writes across walls" | "move destination outside walls" => match outcome {
                    Err(FilesError::Refused { path, reason }) => {
                        assert_eq!(path, PathBuf::from("out/x"), "{name}");
                        assert!(reason.starts_with("outside the zone walls: "), "{name}: {reason}");
                    }
                    other => panic!("{name}: expected Refused, got {other:?}"),
                },
                "move destination folder above walls" | "link move destination folder above walls" => match outcome {
                    Err(FilesError::Refused { path, reason }) => {
                        assert_eq!(path, PathBuf::from("in/x/y/b"), "{name}");
                        assert!(reason.starts_with("outside the zone walls: "), "{name}: {reason}");
                    }
                    other => panic!("{name}: expected Refused, got {other:?}"),
                },
                #[cfg(unix)]
                "write through link outside root" => match outcome {
                    Err(FilesError::Refused { path, .. }) => assert_eq!(path, PathBuf::from("in/link"), "{name}"),
                    other => panic!("{name}: expected Refused, got {other:?}"),
                },
                #[cfg(unix)]
                "write through link inside root" => assert!(outcome.is_ok(), "{name}: {outcome:?}"),
                ".xiu outside walls" => assert!(outcome.is_ok(), "{name}: {outcome:?}"),
                #[cfg(unix)]
                ".xiu link outside root" | "dangling .xiu link" | "done record behind .xiu link" => {
                    assert!(matches!(outcome, Err(FilesError::Refused { .. })), "{name}: {outcome:?}");
                }
                _ => unreachable!(),
            }
            match name {
                "two writes across walls" => {
                    assert!(!root.join("in/x").exists(), "{name}");
                    assert!(!root.join("out/x").exists(), "{name}");
                    let batches = root.join(".xiu/batches");
                    assert!(!batches.exists() || fs::read_dir(batches).unwrap().next().is_none(), "{name}");
                }
                "move destination outside walls" => {
                    assert_eq!(fs::read(root.join("in/source")).unwrap(), b"old\n", "{name}");
                    assert!(!root.join("out/x").exists(), "{name}");
                }
                "move destination folder above walls" | "link move destination folder above walls" => {
                    if name == "move destination folder above walls" {
                        assert_eq!(fs::read(root.join("src/a")).unwrap(), b"old\n", "{name}");
                    }
                    #[cfg(unix)]
                    if name == "link move destination folder above walls" {
                        let link = root.join("src/lnk");
                        assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink(), "{name}");
                        assert_eq!(fs::read_link(link).unwrap(), outside.path().join("target"), "{name}");
                        assert_eq!(fs::read(outside.path().join("target")).unwrap(), b"secret\n", "{name}");
                    }
                    assert!(fs::symlink_metadata(root.join("in/x")).is_err(), "{name}");
                    let batches = root.join(".xiu/batches");
                    assert!(!batches.exists() || fs::read_dir(batches).unwrap()
                        .all(|entry| entry.unwrap().path().extension().is_none_or(|ext| ext != "json")), "{name}");
                }
                ".xiu outside walls" => {
                    assert_eq!(fs::read(root.join("in/x")).unwrap(), b"new\n", "{name}");
                    let records = fs::read_dir(root.join(".xiu/batches")).unwrap()
                        .filter(|entry| entry.as_ref().unwrap().path().extension().is_some_and(|ext| ext == "json"))
                        .count();
                    assert_eq!(records, 1, "{name}");
                }
                #[cfg(unix)]
                ".xiu link outside root" | "dangling .xiu link" => {
                    assert!(!root.join("in/x").exists(), "{name}");
                    assert!(!outside.path().join("batches").exists(), "{name}");
                    assert!(!outside.path().join("gone").exists(), "{name}");
                    assert!(fs::read_dir(outside.path()).unwrap().next().is_none(), "{name}");
                }
                #[cfg(unix)]
                "done record behind .xiu link" => {
                    assert_eq!(fs::read(root.join("in/x")).unwrap(), b"new\n", "{name}");
                    assert_eq!(fs::read_dir(root.join("in")).unwrap().count(), 1, "{name}");
                    assert_eq!(fs::read_dir(root.join("out")).unwrap().count(), 0, "{name}");
                    assert_eq!(fs::read_link(root.join(".xiu")).unwrap(), outside.path(), "{name}");
                    assert_eq!(fs::read_dir(root).unwrap().count(), 3, "{name}");
                    assert_eq!(fs::read_dir(outside.path()).unwrap().count(), 1, "{name}");
                    assert_eq!(fs::read_dir(outside.path().join("batches")).unwrap().count(), 1, "{name}");
                    assert_eq!(fs::read(outside.path().join(format!("batches/{}.json", crate::hash_bytes(b"batch")))).unwrap(), record_before.unwrap(), "{name}");
                }
                #[cfg(unix)]
                "write through link inside root" | "write through link outside root" => {
                    let link = root.join("in/link");
                    let target = if name == "write through link inside root" {
                        root.join("in/target")
                    } else {
                        outside.path().join("target")
                    };
                    assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink(), "{name}");
                    assert_eq!(fs::read_link(link).unwrap(), target, "{name}");
                    let expected: &[u8] = if name == "write through link inside root" { b"new\n" } else { b"old\n" };
                    assert_eq!(fs::read(target).unwrap(), expected, "{name}");
                }
                _ => unreachable!(),
            }
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
