// codechi:test zit
use crate::{apply_batch_with_stop_on, done_changes_on, hash_bytes, BatchItem, Disk, FileChange, FilesError, MemoryDisk, RecordOp};
use crate::RefusedWhy;
use std::path::Path;

#[test]
fn done_changes_on_cases() {
    let disk = MemoryDisk::new();
    let root = Path::new("/repo");
    disk.create_dir_all(root).unwrap();
    disk.write_new(&root.join("a.txt"), b"old\n").unwrap();
    let id = "4bb24efc9641afc5ded1ca77eabb6e2fcf062d2112ccd61bd8bd6acd89180bae";
    assert_eq!(done_changes_on(&disk, root, None, id).unwrap(), None, "no record");
    let items = [BatchItem::Write {
        path: "a.txt".into(), old_hash: Some(hash_bytes(b"old\n")), bytes: b"new\n".to_vec(),
    }];
    apply_batch_with_stop_on(&disk, root, None, b"batch", &items, None).unwrap();
    assert_eq!(done_changes_on(&disk, root, None, id).unwrap(), Some(vec![FileChange {
        op: RecordOp::Write, path: "a.txt".into(), destination: None,
        old_hash: Some(hash_bytes(b"old\n")), new_hash: Some(hash_bytes(b"new\n")),
    }]), "done");
    assert!(matches!(done_changes_on(&disk, root, Some("in"), id), Err(FilesError::Refused { path, reason, why: RefusedWhy::OutsideWalls })
        if path == Path::new("a.txt") && reason == "outside the zone walls: a.txt"), "outside walls");
}
