// codechi:test zit

use super::scratch_dir::ScratchDir;
use crate::{plan_undo_on, BatchOutcome, RealDisk};
use std::fs;

const ID: &str = "4bb24efc9641afc5ded1ca77eabb6e2fcf062d2112ccd61bd8bd6acd89180bae";
const OLD: &str = "01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee"; // "old\n"
const NEW: &str = "7aa7a5359173d05b63cfd682e3c38487f3cb4f7f1d60659fe59fab1505977d4c"; // "new\n"

#[test]
fn plan_undo_on_real_cases() {
    let dir = ScratchDir::new();
    fs::create_dir_all(dir.path().join(".xiu/batches")).unwrap();
    fs::write(
        dir.path().join(format!(".xiu/batches/{ID}.json")),
        format!(
            r#"{{"batch_id":"{ID}","state":"done","files":[{{"op":"write","path":"a.txt","destination":null,"old_content":"6f6c640a","old_hash":"{OLD}","new_hash":"{NEW}"}}]}}"#
        ),
    )
    .unwrap();
    fs::write(dir.path().join("a.txt"), "old\n").unwrap();
    let expected = BatchOutcome { batch_id: ID.to_string(), files: vec![], already_done: true };
    assert_eq!(plan_undo_on(&RealDisk, dir.path(), None, ID).unwrap(), expected);
    fs::write(dir.path().join("a.txt"), b"other").unwrap();
    assert!(matches!(plan_undo_on(&RealDisk, dir.path(), None, ID),
        Err(crate::FilesError::Stale { path, .. }) if path == std::path::Path::new("a.txt")));
    assert!(matches!(plan_undo_on(&RealDisk, dir.path(), Some("inside"), ID),
        Err(crate::FilesError::Refused { path, .. }) if path == std::path::Path::new("a.txt")));
    assert_eq!(fs::read(dir.path().join("a.txt")).unwrap(), b"other");
}

#[cfg(unix)]
#[test]
fn plan_undo_on_real_folder_at_side_linked_root() {
    let dir = ScratchDir::new();
    fs::create_dir(dir.path().join("real")).unwrap();
    fs::write(dir.path().join("real/a.txt"), b"old\n").unwrap();
    let root = dir.path().join("link");
    std::os::unix::fs::symlink("real", &root).unwrap();
    let items = [crate::BatchItem::Write {
        path: "a.txt".into(), old_hash: Some(OLD.into()), bytes: b"new\n".to_vec(),
    }];
    let outcome = crate::apply_batch_with_stop_on(&RealDisk, &root, None, b"batch", &items, None).unwrap();
    fs::remove_file(dir.path().join("real/a.txt")).unwrap();
    fs::create_dir(dir.path().join("real/a.txt")).unwrap();
    match plan_undo_on(&RealDisk, &root, None, &outcome.batch_id) {
        Err(crate::FilesError::Disk { path, action, source }) => {
            assert_eq!(path, std::path::Path::new("a.txt"));
            assert_eq!(action, "read");
            assert_eq!(source.kind(), std::io::ErrorKind::IsADirectory);
        }
        other => panic!("expected Disk error, got {other:?}"),
    }
}
