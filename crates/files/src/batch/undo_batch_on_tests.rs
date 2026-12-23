// codechi:test zit
use super::plan_undo_on_tests::{ID, NEW, OLD};
use crate::{apply_batch_with_stop_on, undo_batch_on, BatchItem, BatchOutcome, Disk, FileChange, FilesError, MemoryDisk, RecordOp};
use crate::RefusedWhy;
use std::path::Path;

#[test]
fn undo_batch_on_cases() {
    let disk = MemoryDisk::new();
    let root = Path::new("/repo");
    disk.create_dir_all(root).unwrap();
    let record = format!(".xiu/batches/{ID}.json");
    assert!(matches!(undo_batch_on(&disk, root, None, ID),
        Err(FilesError::Refused { path, why: RefusedWhy::Record, .. }) if path == Path::new(&record)));
    disk.write_new(&root.join("a.txt"), b"old\n").unwrap();
    let items = [BatchItem::Write { path: "a.txt".into(), old_hash: Some(OLD.into()), bytes: b"new\n".to_vec() }];
    apply_batch_with_stop_on(&disk, root, None, b"batch", &items, None).unwrap();
    let before = disk.read(&root.join(&record)).unwrap();
    assert!(matches!(undo_batch_on(&disk, root, Some("in"), ID),
        Err(FilesError::Refused { path, why: RefusedWhy::OutsideWalls, .. }) if path == Path::new("a.txt")));
    assert_eq!(disk.read(&root.join("a.txt")).unwrap(), b"new\n");
    assert_eq!(disk.read(&root.join(record)).unwrap(), before);
    assert_eq!(undo_batch_on(&disk, root, None, ID).unwrap(), BatchOutcome {
        batch_id: ID.into(), already_done: false, files: vec![FileChange {
            op: RecordOp::Write, path: "a.txt".into(), destination: None,
            old_hash: Some(NEW.into()), new_hash: Some(OLD.into()),
        }],
    });
    assert_eq!(disk.read(&root.join("a.txt")).unwrap(), b"old\n");
}
