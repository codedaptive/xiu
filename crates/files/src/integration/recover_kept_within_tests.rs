// codechi:test zit
#![cfg(unix)]

use super::scratch_dir::ScratchDir;
use crate::{plan_recovery_on, recover_on, FilesError, Kept, KeptOp, KeptSide, RealDisk, Recovered, RecoveryAction};
use std::fs;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

const OLD: &str = "01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee";
const NEW: &str = "7aa7a5359173d05b63cfd682e3c38487f3cb4f7f1d60659fe59fab1505977d4c";

fn pending(root: &Path, id: &str, path: &str) -> PathBuf {
    let record = root.join(format!(".xiu/batches/{id}.json"));
    fs::create_dir_all(record.parent().unwrap()).unwrap();
    fs::write(&record, format!(r#"{{"batch_id":"{id}","state":"pending","files":[{{"op":"write","path":"{path}","destination":null,"old_content":"6f6c640a","old_hash":"{OLD}","new_hash":"{NEW}"}}]}}"#)).unwrap();
    record
}

#[test]
fn recover_within_kept_cases() {
    for (name, continues_inside, two_kept) in [
        ("outside only", false, false),
        ("continues inside", true, false),
        ("two kept records", false, true),
    ] {
        let dir = ScratchDir::new();
        let root = dir.path();
        fs::create_dir(root.join("outside")).unwrap();
        fs::create_dir(root.join("inside")).unwrap();
        fs::write(root.join("outside/f.txt"), b"new\n").unwrap();
        let second = if continues_inside {
            fs::write(root.join("inside/f.txt"), b"new\n").unwrap();
            Some(pending(root, "b", "inside/f.txt"))
        } else { None };
        let kept_second = if two_kept {
            fs::write(root.join("outside/g.txt"), b"new\n").unwrap();
            fs::write(root.join("outside/h.txt"), b"new\n").unwrap();
            let record = root.join(".xiu/batches/b.json");
            fs::create_dir_all(record.parent().unwrap()).unwrap();
            fs::write(&record, format!(r#"{{"batch_id":"b","state":"pending","files":[{{"op":"write","path":"outside/g.txt","destination":null,"old_content":"6f6c640a","old_hash":"{OLD}","new_hash":"{NEW}"}},{{"op":"write","path":"outside/h.txt","destination":null,"old_content":"6f6c640a","old_hash":"{OLD}","new_hash":"{NEW}"}}]}}"#)).unwrap();
            Some(record)
        } else { None };
        let first = pending(root, "a", "outside/f.txt");
        let temp = root.join("outside/.f.txt.xiu-tmp-1");
        fs::write(&temp, b"temp").unwrap();
        let report = recover_on(&RealDisk, root, Some("inside"));
        let expected_kept = if kept_second.is_some() {
            vec![Kept { batch_id: "a".into(), paths: vec!["outside/f.txt".into()], sides: vec![
                     KeptSide { path: "outside/f.txt".into(), link: false, op: KeptOp::Write },
                 ] },
                 Kept { batch_id: "b".into(), paths: vec!["outside/g.txt".into(), "outside/h.txt".into()], sides: vec![
                     KeptSide { path: "outside/g.txt".into(), link: false, op: KeptOp::Write },
                     KeptSide { path: "outside/h.txt".into(), link: false, op: KeptOp::Write },
                 ] }]
        } else {
            vec![Kept { batch_id: "a".into(), paths: vec!["outside/f.txt".into()], sides: vec![
                KeptSide { path: "outside/f.txt".into(), link: false, op: KeptOp::Write },
            ] }]
        };
        assert_eq!(report.kept, expected_kept, "{name}");
        assert!(report.stopped.is_none(), "{name}: {:?}", report.stopped);
        let expected = if second.is_some() { vec![Recovered { batch_id: "b".into(), action: RecoveryAction::Undone, files: vec!["inside/f.txt".into()] }] } else { vec![] };
        assert_eq!(report.recovered, expected, "{name}");
        assert!(first.exists(), "{name}");
        assert_eq!(fs::read(temp).unwrap(), b"temp", "{name}");
        assert_eq!(fs::read(root.join("outside/f.txt")).unwrap(), b"new\n", "{name}");
        if let Some(record) = kept_second {
            assert!(record.exists());
            assert_eq!(fs::read(root.join("outside/g.txt")).unwrap(), b"new\n");
            assert_eq!(fs::read(root.join("outside/h.txt")).unwrap(), b"new\n");
        }
        if let Some(second) = second {
            assert!(!second.exists());
            assert_eq!(fs::read(root.join("inside/f.txt")).unwrap(), b"old\n");
        }
    }
    check_kept_side_cases(|root, walls| recover_on(&RealDisk, root, walls));
}

#[test]
fn recover_within_root_refusals_before_walls() {
    for name in ["outside root link", "unreadable delete"] {
        let dir = ScratchDir::new();
        let outside = ScratchDir::new();
        let root = dir.path();
        fs::create_dir(root.join("outside")).unwrap();
        let target = outside.path().join("target");
        fs::write(&target, b"new\n").unwrap();
        let record = if name == "outside root link" {
            symlink(&target, root.join("outside/lnk")).unwrap();
            pending(root, "a", "outside/lnk")
        } else {
            let record = pending(root, "a", "outside/f.txt");
            let json = serde_json::json!({"batch_id":"a", "state":"pending", "files":[{
                "op":"delete", "path":"outside/f.txt", "destination":"outside/dest",
                "old_content":null, "old_hash":null, "new_hash":null
            }]});
            fs::write(&record, serde_json::to_vec(&json).unwrap()).unwrap();
            record
        };
        let report = recover_on(&RealDisk, root, Some("inside"));
        match report.stopped {
            Some(FilesError::Refused { path, reason }) => {
                if name == "outside root link" {
                    assert_eq!(path, Path::new("outside/lnk"), "{name}");
                } else {
                    assert_eq!(path, Path::new("outside/f.txt"), "{name}");
                    assert_eq!(reason, "unreadable batch record", "{name}");
                }
            }
            other => panic!("{name}: expected Refused, got {other:?}"),
        }
        assert!(report.kept.is_empty(), "{name}");
        assert!(report.recovered.is_empty(), "{name}");
        assert!(record.exists(), "{name}");
        assert_eq!(fs::read(&target).unwrap(), b"new\n", "{name}");
    }
}

#[test]
fn plan_recovery_within_kept() {
    let dir = ScratchDir::new();
    let root = dir.path();
    fs::create_dir(root.join("outside")).unwrap();
    fs::write(root.join("outside/f.txt"), b"new\n").unwrap();
    let record = pending(root, "a", "outside/f.txt");
    let before = fs::read(&record).unwrap();
    let report = plan_recovery_on(&RealDisk, root, Some("inside"));
    assert_eq!(report.kept, vec![Kept { batch_id: "a".into(), paths: vec!["outside/f.txt".into()], sides: vec![
        KeptSide { path: "outside/f.txt".into(), link: false, op: KeptOp::Write },
    ] }]);
    assert!(report.recovered.is_empty());
    assert!(report.stopped.is_none());
    assert_eq!(fs::read(&record).unwrap(), before);
    assert_eq!(fs::read(root.join("outside/f.txt")).unwrap(), b"new\n");
    check_kept_side_cases(|root, walls| plan_recovery_on(&RealDisk, root, walls));
}

fn check_kept_side_cases(recover: fn(&Path, Option<&str>) -> crate::RecoveryReport) {
    let link_text = "/outside-root-target";
    let link_hash = crate::link_hash(Path::new(link_text));
    for (name, files, paths, sides) in [
        (
            "link delete outside and write inside",
            serde_json::json!([
                {"op":"delete", "path":"outside/link", "destination":null, "old_content":null,
                 "old_hash":link_hash, "new_hash":null, "link":link_text},
                {"op":"write", "path":"inside/f.txt", "destination":null, "old_content":"6f6c640a",
                 "old_hash":OLD, "new_hash":NEW}
            ]),
            vec!["outside/link".into()],
            vec![
                KeptSide { path: "outside/link".into(), link: true, op: KeptOp::Delete },
                KeptSide { path: "inside/f.txt".into(), link: false, op: KeptOp::Write },
            ],
        ),
        (
            "link move from outside to inside",
            serde_json::json!([
                {"op":"move", "path":"outside/link", "destination":"inside/link", "old_content":null,
                 "old_hash":link_hash, "new_hash":null, "link":link_text}
            ]),
            vec!["outside/link".into()],
            vec![
                KeptSide { path: "outside/link".into(), link: true, op: KeptOp::MoveSource },
                KeptSide { path: "inside/link".into(), link: true, op: KeptOp::MoveDestination },
            ],
        ),
    ] {
        let dir = ScratchDir::new();
        let root = dir.path();
        fs::create_dir(root.join("outside")).unwrap();
        fs::create_dir(root.join("inside")).unwrap();
        fs::write(root.join("inside/f.txt"), b"new\n").unwrap();
        symlink(link_text, root.join("inside/link")).unwrap();
        let record = root.join(".xiu/batches/a.json");
        fs::create_dir_all(record.parent().unwrap()).unwrap();
        fs::write(&record, serde_json::to_vec(&serde_json::json!({
            "batch_id":"a", "state":"pending", "files":files
        })).unwrap()).unwrap();
        let report = recover(root, Some("inside"));
        assert_eq!(report.kept, vec![Kept { batch_id: "a".into(), paths, sides }], "{name}");
        assert!(report.stopped.is_none(), "{name}: {:?}", report.stopped);
        assert!(report.recovered.is_empty(), "{name}");
        assert!(record.exists(), "{name}");
    }
}

#[test]
fn recover_within_refuses_outside_root_without_walls() {
    let dir = ScratchDir::new();
    let outside = ScratchDir::new();
    let root = dir.path();
    fs::write(outside.path().join("f.txt"), b"new\n").unwrap();
    symlink(outside.path(), root.join("escape")).unwrap();
    let record = pending(root, "a", "escape/f.txt");
    let report = recover_on(&RealDisk, root, None);
    assert!(matches!(report.stopped, Some(FilesError::Refused { .. })));
    assert!(report.kept.is_empty());
    assert!(report.recovered.is_empty());
    assert!(record.exists());
    assert_eq!(fs::read(outside.path().join("f.txt")).unwrap(), b"new\n");
}
