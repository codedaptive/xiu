// codechi:test zit
//! recover_within with no walls: finished records stay, pending records with escaping paths or links out of the root
//! are refused unchanged, and a refusal keeps the records undone before it.

use super::assert_partial_report::assert_partial_report;
use super::first_record::FIRST_RECORD;
use super::pending_records_fixture::pending_records_fixture;
use super::scratch_dir::ScratchDir;
use super::second_record::SECOND_RECORD;
use crate::{recover_within, FilesError};
#[cfg(unix)]
use crate::{Recovered, RecoveryAction};
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::symlink;
use std::path::PathBuf;

const DONE: &str = r#"{"batch_id":"d","state":"done","files":[]}"#;

#[test]
fn recover_within_cases() {
    let cases = [("no .xiu", None), ("done record", Some(DONE))];
    for (name, record) in cases {
        let dir = ScratchDir::new();
        let record_file = dir.path().join(".xiu/batches/d.json");
        if let Some(text) = record {
            fs::create_dir_all(dir.path().join(".xiu/batches")).unwrap();
            fs::write(&record_file, text).unwrap();
        }
        let report = recover_within(dir.path(), None);
        assert!(report.stopped.is_none(), "{name}: stopped: {:?}", report.stopped);
        assert_eq!(report.recovered, vec![], "{name}");
        assert_eq!(fs::read_to_string(&record_file).ok().as_deref(), record, "{name}: record after");
    }
}

#[test]
fn recover_within_invalid_record_path_cases() {
    let mut failed = Vec::new();
    for name in ["parent path", "absolute path"] {
        if std::panic::catch_unwind(|| {
            let dir = ScratchDir::new();
            let outside = ScratchDir::new();
            let root = dir.path().join("root");
            fs::create_dir_all(root.join(".xiu/batches")).unwrap();
            let absolute = outside.path().join("x.txt");
            let path = match name {
                "parent path" => PathBuf::from("../x.txt"),
                "absolute path" => absolute.clone(),
                _ => unreachable!(),
            };
            let record = serde_json::to_vec(&serde_json::json!({
                "batch_id": "4bb24efc9641afc5ded1ca77eabb6e2fcf062d2112ccd61bd8bd6acd89180bae",
                "state": "pending", "files": [{
                    "op": "write", "path": path, "destination": null, "old_content": "6f6c640a",
                    "old_hash": "01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee", "new_hash": null
                }]
            })).unwrap();
            let record_file = root.join(".xiu/batches/4bb24efc9641afc5ded1ca77eabb6e2fcf062d2112ccd61bd8bd6acd89180bae.json");
            fs::write(&record_file, &record).unwrap();
            let report = recover_within(&root, None);
            assert_eq!(fs::read(&record_file).ok().as_deref(), Some(record.as_slice()), "{name}: record changed");
            assert!(!dir.path().join("x.txt").exists(), "{name}: parent target written");
            assert!(!absolute.exists(), "{name}: absolute target written");
            match report.stopped {
                Some(FilesError::Refused { path: found, .. }) => assert_eq!(found, path, "{name}"),
                other => panic!("{name}: expected refused, got {other:?}"),
            }
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn recover_within_partial_report_cases() {
    let dir = pending_records_fixture();
    let root = dir.path();
    let second_record = fs::read(root.join(SECOND_RECORD)).unwrap();
    assert_partial_report(recover_within(root, None));
    assert_eq!(fs::read(root.join("first.txt")).unwrap(), b"old\n");
    assert!(!root.join(FIRST_RECORD).exists());
    assert_eq!(fs::read(root.join("second.txt")).unwrap(), b"other\n");
    assert_eq!(fs::read(root.join(SECOND_RECORD)).unwrap(), second_record);
}

#[cfg(unix)]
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

#[cfg(unix)]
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

#[cfg(unix)]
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

#[cfg(unix)]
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
        Some(FilesError::Refused { path, reason }) => {
            assert_eq!(path.to_str(), Some(".xiu/batches"));
            assert_eq!(reason, "outside the repository root: .xiu/batches");
        }
        other => panic!("expected Refused, got {other:?}"),
    }
    assert_eq!(fs::read(root.join("f.txt")).unwrap(), b"new\n");
    assert!(record_file.exists());
}

#[cfg(unix)]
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

#[test]
fn recover_within_parses_all_before_restore() {
    let dir = pending_records_fixture();
    let root = dir.path();
    fs::write(root.join(SECOND_RECORD), b"{").unwrap();
    let report = recover_within(root, None);
    assert!(matches!(report.stopped, Some(FilesError::Refused { path, .. }) if path == std::path::Path::new(SECOND_RECORD)));
    assert!(report.recovered.is_empty());
    assert!(report.kept.is_empty());
    assert_eq!(fs::read(root.join("first.txt")).unwrap(), b"new\n");
    assert!(root.join(FIRST_RECORD).exists());
    assert_eq!(fs::read(root.join(SECOND_RECORD)).unwrap(), b"{");
}

#[cfg(not(unix))]
#[test]
fn recover_within_preflights_unsupported_links() {
    let dir = pending_records_fixture();
    let root = dir.path();
    for (record, id, path) in [(SECOND_RECORD, "b", "link"), (".xiu/batches/c.json", "c", "outside")] {
        let json = serde_json::json!({"batch_id":id, "state":"pending", "files":[{
            "op":"delete", "path":path, "destination":null, "old_content":null,
            "old_hash":"abc", "new_hash":null, "link":"target"
        }]});
        fs::write(root.join(record), serde_json::to_vec(&json).unwrap()).unwrap();
    }
    let report = recover_within(root, Some("first.txt:link"));
    assert!(matches!(report.stopped, Some(FilesError::Refused { path, .. }) if path == std::path::Path::new("link")));
    assert!(report.recovered.is_empty());
    assert_eq!(report.kept.len(), 1);
    assert_eq!(report.kept[0].batch_id, "c");
    assert_eq!(fs::read(root.join("first.txt")).unwrap(), b"new\n");
    assert!(root.join(FIRST_RECORD).exists());
    assert!(root.join(SECOND_RECORD).exists());
}
