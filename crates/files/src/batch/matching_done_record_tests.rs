// codechi:test zit
use super::matching_done_record;
use crate::disk::MemoryDisk;
use crate::record::Side;
use crate::walls::Fence;
use crate::{hash_bytes, BatchRecord, BatchState, Disk, FilesError, RecordFile, RecordOp};
use crate::RefusedWhy;
use std::path::Path;

#[test]
fn matching_done_record_cases() {
    let disk = MemoryDisk::new();
    let root = Path::new("/repo");
    let fence = Fence { walls: None };
    disk.create_dir_all(root).unwrap();
    let side = root.join("a");
    disk.write_new(&side, b"old").unwrap();
    let mut record = BatchRecord {
        batch_id: hash_bytes(b"batch"), state: BatchState::Pending,
        files: vec![RecordFile {
            op: RecordOp::Write, path: "a".into(), destination: None, link: None,
            old_content: Some("6f6c64".into()), old_hash: Some(hash_bytes(b"old")), new_hash: Some(hash_bytes(b"new")),
        }],
    };
    let refuse = |sides: &[Side]| Err(FilesError::refused_as(&sides[0].path, "blocked", RefusedWhy::OutsideWalls));
    assert_eq!(matching_done_record(&disk, root, fence, record.clone(), refuse).unwrap(), None, "pending");
    record.state = BatchState::Done;
    assert!(matches!(matching_done_record(&disk, root, fence, record.clone(), refuse),
        Err(FilesError::Refused { path, reason, why: RefusedWhy::OutsideWalls }) if path == Path::new("a") && reason == "blocked"
    ), "check refuses");
    assert_eq!(matching_done_record(&disk, root, fence, record.clone(), |_| Ok(())).unwrap(), None, "changed side");
    disk.remove_file(&side).unwrap();
    disk.write_new(&side, b"new").unwrap();
    assert_eq!(matching_done_record(&disk, root, fence, record.clone(), |_| Ok(())).unwrap(), Some(record), "done matching");
}
