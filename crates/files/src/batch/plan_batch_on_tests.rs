// codechi:test zit
use crate::{hash_bytes, plan_batch_on, BatchItem, BatchOutcome, Disk, FileChange, FilesError, MemoryDisk, RecordOp};
use std::io::ErrorKind;
use crate::RefusedWhy;
use std::path::Path;

#[test]
fn plan_batch_on_cases() {
    let disk = MemoryDisk::new();
    let root = Path::new("/repo");
    disk.create_dir_all(root).unwrap();
    disk.write_new(&root.join("a.txt"), b"old\n").unwrap();
    let items = [BatchItem::Write {
        path: "a.txt".into(), old_hash: Some(hash_bytes(b"old\n")), bytes: b"new\n".to_vec(),
    }];
    for walls in [None, Some("in")] {
        let result = plan_batch_on(&disk, root, walls, b"batch", &items);
        if walls.is_none() {
            assert_eq!(result.unwrap(), BatchOutcome {
                batch_id: "4bb24efc9641afc5ded1ca77eabb6e2fcf062d2112ccd61bd8bd6acd89180bae".into(),
                files: vec![FileChange {
                    op: RecordOp::Write, path: "a.txt".into(), destination: None,
                    old_hash: Some(hash_bytes(b"old\n")), new_hash: Some(hash_bytes(b"new\n")),
                }],
                already_done: false,
            });
        } else {
            assert!(matches!(result, Err(FilesError::Refused { path, reason, why: RefusedWhy::OutsideWalls })
                if path == Path::new("a.txt") && reason == "outside the zone walls: a.txt"));
        }
        assert_eq!(disk.read(&root.join("a.txt")).unwrap(), b"old\n", "{walls:?}");
        assert_eq!(disk.symlink_metadata(&root.join(".xiu")).unwrap_err().kind(), ErrorKind::NotFound, "{walls:?}");
    }
}
