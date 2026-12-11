#![cfg(unix)]

use super::scratch_dir_tests::ScratchDir;
use crate::{plan_recovery_within, recover_within, FilesError, Kept, Recovered, RecoveryAction};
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
    for name in ["outside only", "continues inside"] {
        let dir = ScratchDir::new();
        let root = dir.path();
        fs::create_dir(root.join("outside")).unwrap();
        fs::create_dir(root.join("inside")).unwrap();
        fs::write(root.join("outside/f.txt"), b"new\n").unwrap();
        let first = pending(root, "a", "outside/f.txt");
        let second = if name == "continues inside" {
            fs::write(root.join("inside/f.txt"), b"new\n").unwrap();
            Some(pending(root, "b", "inside/f.txt"))
        } else { None };
        let report = recover_within(root, Some("inside"));
        assert_eq!(report.kept, vec![Kept { batch_id: "a".into(), paths: vec!["outside/f.txt".into()] }], "{name}");
        assert!(report.stopped.is_none(), "{name}: {:?}", report.stopped);
        let expected = if second.is_some() { vec![Recovered { batch_id: "b".into(), action: RecoveryAction::Undone, files: vec!["inside/f.txt".into()] }] } else { vec![] };
        assert_eq!(report.recovered, expected, "{name}");
        assert!(first.exists(), "{name}");
        assert_eq!(fs::read(root.join("outside/f.txt")).unwrap(), b"new\n", "{name}");
        if let Some(second) = second {
            assert!(!second.exists());
            assert_eq!(fs::read(root.join("inside/f.txt")).unwrap(), b"old\n");
        }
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
    let report = plan_recovery_within(root, Some("inside"));
    assert_eq!(report.kept, vec![Kept { batch_id: "a".into(), paths: vec!["outside/f.txt".into()] }]);
    assert!(report.recovered.is_empty());
    assert!(report.stopped.is_none());
    assert_eq!(fs::read(&record).unwrap(), before);
    assert_eq!(fs::read(root.join("outside/f.txt")).unwrap(), b"new\n");
}

#[test]
fn recover_within_refuses_outside_root_without_walls() {
    let dir = ScratchDir::new();
    let outside = ScratchDir::new();
    let root = dir.path();
    fs::write(outside.path().join("f.txt"), b"new\n").unwrap();
    symlink(outside.path(), root.join("escape")).unwrap();
    let record = pending(root, "a", "escape/f.txt");
    let report = recover_within(root, None);
    assert!(matches!(report.stopped, Some(FilesError::Refused { .. })));
    assert!(report.kept.is_empty());
    assert!(report.recovered.is_empty());
    assert!(record.exists());
    assert_eq!(fs::read(outside.path().join("f.txt")).unwrap(), b"new\n");
}
