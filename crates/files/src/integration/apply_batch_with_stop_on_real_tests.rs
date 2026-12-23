// codechi:test zit

use super::scratch_dir::ScratchDir;
use crate::write::under_a_file::UNDER_A_FILE;
use crate::{apply_batch_with_stop_on, plan_batch_on, BatchItem, FilesError, RealDisk};
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::PathBuf;

type Call = fn(&std::path::Path, Option<&str>, &[u8], &[BatchItem]) -> Result<crate::BatchOutcome, FilesError>;
const PLAN: Call = |r, w, c, i| plan_batch_on(&RealDisk, r, w, c, i);
const APPLY: Call = |r, w, c, i| apply_batch_with_stop_on(&RealDisk, r, w, c, i, None);

const OLD: &str = "01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee"; // "old\n"

#[test]
fn apply_batch_with_stop_on_real_cases() {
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
        #[cfg(unix)]
        ("read failure through link", None),
        ("move destination outside walls", None),
        ("write folder above walls", Some(("in/x/y/b", "outside the zone walls: in/x"))),
        ("move destination folder above walls", Some(("in/x/y/b", "outside the zone walls: in/x"))),
        #[cfg(unix)]
        ("link move destination folder above walls", Some(("in/x/y/b", "outside the zone walls: in/x"))),
        ("write under file", Some(("in/f/x", UNDER_A_FILE))),
        ("delete under file", Some(("in/f/x", UNDER_A_FILE))),
        ("move under file", Some(("in/f/x", UNDER_A_FILE))),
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
                #[cfg(unix)]
                "read failure through link" => {
                    let target = root.join("in/target");
                    fs::write(&target, b"old\n").unwrap();
                    symlink(&target, root.join("in/link")).unwrap();
                    fs::set_permissions(&target, fs::Permissions::from_mode(0o000)).unwrap();
                    assert!(fs::read(&target).is_err(), "{name}: target is still readable");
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
            let planned = plan_first.map(|_| plan_batch_on(&RealDisk, root, walls, b"batch", &items));
            let outcome = apply_batch_with_stop_on(&RealDisk, root, walls, b"batch", &items, None);
            #[cfg(unix)]
            if name == "read failure through link" {
                fs::set_permissions(root.join("in/target"), fs::Permissions::from_mode(0o644)).unwrap();
            }
            if let Some((expected_path, expected_reason)) = plan_first {
                let (plan_path, plan_reason) = match planned.unwrap() {
                    Err(FilesError::Refused { path, reason, .. }) => (path, reason),
                    other => panic!("{name}: expected plan Refused, got {other:?}"),
                };
                let (apply_path, apply_reason) = match &outcome {
                    Err(FilesError::Refused { path, reason, .. }) => (path, reason),
                    other => panic!("{name}: expected apply Refused, got {other:?}"),
                };
                assert_eq!(plan_path, PathBuf::from(expected_path), "{name}");
                assert_eq!(apply_path, &plan_path, "{name}");
                assert_eq!(apply_reason, &plan_reason, "{name}");
                assert_eq!(plan_reason, expected_reason, "{name}");
                if expected_reason == UNDER_A_FILE {
                    assert_eq!(fs::read(root.join("in/f")).unwrap(), b"parent\n", "{name}");
                    if name == "move under file" {
                        assert_eq!(fs::read(root.join("in/source")).unwrap(), b"old\n", "{name}");
                    }
                } else {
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
                    Err(FilesError::Refused { path, reason, .. }) => {
                        assert_eq!(path, PathBuf::from("out/x"), "{name}");
                        assert_eq!(reason, "outside the zone walls: out/x", "{name}");
                    }
                    other => panic!("{name}: expected Refused, got {other:?}"),
                },
                #[cfg(unix)]
                "write through link outside root" => match outcome {
                    Err(FilesError::Refused { path, .. }) => assert_eq!(path, PathBuf::from("in/link"), "{name}"),
                    other => panic!("{name}: expected Refused, got {other:?}"),
                },
                #[cfg(unix)]
                "read failure through link" => match outcome {
                    Err(FilesError::Disk { path, action: "read", .. }) => {
                        assert_eq!(path, PathBuf::from("in/link"), "{name}");
                    }
                    other => panic!("{name}: expected Disk read error, got {other:?}"),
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
                #[cfg(unix)]
                "read failure through link" => {
                    assert_eq!(fs::read_link(root.join("in/link")).unwrap(), root.join("in/target"), "{name}");
                    assert_eq!(fs::read(root.join("in/target")).unwrap(), b"old\n", "{name}");
                    let batches = root.join(".xiu/batches");
                    assert!(!batches.exists() || fs::read_dir(batches).unwrap().next().is_none(), "{name}");
                }
                _ => unreachable!(),
            }
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[cfg(unix)]
#[test]
fn apply_batch_with_stop_on_disk_failure_cases() {
    let dir = ScratchDir::new();
    let root = dir.path();
    fs::write(root.join("a.txt"), "old\n").unwrap();
    fs::create_dir(root.join("locked")).unwrap();
    fs::write(root.join("locked/b.txt"), "old\n").unwrap();
    fs::set_permissions(root.join("locked"), fs::Permissions::from_mode(0o555)).unwrap();
    let items = [
        BatchItem::Write { path: "a.txt".into(), old_hash: Some(OLD.into()), bytes: b"new\n".to_vec() },
        BatchItem::Write { path: "locked/b.txt".into(), old_hash: Some(OLD.into()), bytes: b"new\n".to_vec() },
    ];
    let outcome = apply_batch_with_stop_on(&RealDisk, root, None, b"batch", &items, None);
    fs::set_permissions(root.join("locked"), fs::Permissions::from_mode(0o755)).unwrap();
    match outcome {
        Err(FilesError::Disk { path, action: "write", .. }) => assert_eq!(path, PathBuf::from("locked/b.txt")),
        other => panic!("expected a disk write error, got {other:?}"),
    }
    assert_eq!(fs::read_to_string(root.join("a.txt")).unwrap(), "old\n");
    assert_eq!(fs::read_to_string(root.join("locked/b.txt")).unwrap(), "old\n");
    assert_eq!(fs::read_dir(root.join(".xiu/batches")).unwrap().count(), 0);
}

#[cfg(unix)]
#[test]
fn apply_batch_with_stop_on_path_cases() {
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
            let outcome = apply_batch_with_stop_on(&RealDisk, &root, None, b"path cases", &[item], None);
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

#[test]
fn batch_hash_boundaries() {
    let move_item = |old_hash| BatchItem::Move { path: "gone".into(), destination: "dest".into(), old_hash };
    let write = |path: &str, old_hash| BatchItem::Write { path: path.into(), old_hash, bytes: b"new".to_vec() };
    for (name, item, expected, found) in [
        ("move missing", move_item(None), None, None),
        ("move stale", move_item(Some(OLD.into())), Some(OLD), None),
        ("delete stale", BatchItem::Delete { path: "gone".into(), old_hash: Some(OLD.into()) }, Some(OLD), None),
        ("write stale", write("gone", Some(OLD.into())), Some(OLD), None),
        ("create occupied", write("here", None), None, Some(OLD)),
    ] {
        let dir = ScratchDir::new();
        let root = dir.path();
        fs::write(root.join("here"), b"old\n").unwrap();
        for call in [PLAN, APPLY] {
            match call(root, None, b"batch", std::slice::from_ref(&item)) {
                Err(FilesError::Missing { path }) if expected.is_none() && found.is_none() => {
                    assert_eq!(path, PathBuf::from("gone"), "{name}");
                }
                Err(FilesError::Stale { path, expected: want, found: got }) if expected != found => {
                    assert_eq!(path, PathBuf::from(if found.is_some() { "here" } else { "gone" }), "{name}");
                    assert_eq!((want.as_deref(), got.as_deref()), (expected, found), "{name}");
                }
                other => panic!("{name}: {other:?}"),
            }
            assert_eq!(fs::read(root.join("here")).unwrap(), b"old\n", "{name}");
            assert_eq!(fs::read_dir(root).unwrap().count(), 1, "{name}");
        }
    }
}

#[cfg(unix)]
#[test]
fn batch_refuses_socket_through_link() {
    let dir = ScratchDir::new();
    let root = dir.path();
    let _socket = std::os::unix::net::UnixDatagram::bind(root.join("t")).unwrap();
    symlink("t", root.join("link")).unwrap();
    let item = BatchItem::Write { path: "link".into(), old_hash: Some(OLD.into()), bytes: vec![] };
    let result = apply_batch_with_stop_on(&RealDisk, root, None, b"batch", &[item], None);
    assert!(matches!(result, Err(FilesError::Refused { path, reason, .. }) if path == std::path::Path::new("link") && reason == "is not a regular file"));
    assert!(!root.join(".xiu").exists());
}

#[cfg(windows)]
#[test]
fn batch_refuses_link_removal() {
    let dir = ScratchDir::new();
    let root = dir.path();
    fs::write(root.join("target"), b"old\n").unwrap();
    std::os::windows::fs::symlink_file("target", root.join("link")).unwrap();
    let old_hash = Some(crate::link_hash(std::path::Path::new("target")));
    let delete = BatchItem::Delete { path: "link".into(), old_hash: old_hash.clone() };
    let moved = BatchItem::Move { path: "link".into(), destination: "dest".into(), old_hash };
    let cases: [(&str, Call, &BatchItem); 4] = [
        ("plan delete", PLAN, &delete),
        ("apply delete", APPLY, &delete),
        ("plan move", PLAN, &moved),
        ("apply move", APPLY, &moved),
    ];
    for (name, call, item) in cases {
        let items = [BatchItem::Write { path: "first".into(), old_hash: None, bytes: vec![1] }, item.clone()];
        let result = call(root, None, b"batch", &items);
        assert!(matches!(result, Err(FilesError::Refused { path, .. }) if path == std::path::Path::new("link")), "{name}");
        assert_eq!(fs::read_link(root.join("link")).unwrap(), PathBuf::from("target"), "{name}");
        assert_eq!(fs::read(root.join("target")).unwrap(), b"old\n", "{name}");
        assert_eq!(fs::read_dir(root).unwrap().count(), 2, "{name}");
    }
}
