// codechi:test zit
use super::{finished_batch_within, write_record};
use crate::disk::MemoryDisk;
use crate::{hash_bytes, BatchRecord, BatchState, Disk, FileChange, FilesError, RecordFile, RecordOp};
use std::io::ErrorKind;
use std::path::Path;

#[test]
fn finished_batch_within_cases() {
    let disk = MemoryDisk::new();
    let root = Path::new("/repo");
    disk.create_dir_all(root).unwrap();
    let side = root.join("a");
    disk.write_new(&side, b"new").unwrap();
    let probe = || finished_batch_within(&disk, root, None, b"batch");
    let mut record = BatchRecord {
        batch_id: hash_bytes(b"batch"), state: BatchState::Pending,
        files: vec![RecordFile {
            op: RecordOp::Write, path: "a".into(), destination: None, link: None,
            old_content: Some("6f6c64".into()), old_hash: Some(hash_bytes(b"old")), new_hash: Some(hash_bytes(b"new")),
        }],
    };
    assert_eq!(probe().unwrap(), None, "no record");
    write_record(&disk, root, &record).unwrap();
    assert_eq!(probe().unwrap(), None, "pending");
    record.state = BatchState::Done;
    write_record(&disk, root, &record).unwrap();
    assert_eq!(probe().unwrap(), Some(vec![FileChange {
        op: RecordOp::Write, path: "a".into(), destination: None,
        old_hash: Some(hash_bytes(b"old")), new_hash: Some(hash_bytes(b"new")),
    }]), "done");
    assert_eq!(finished_batch_within(&disk, root, None, b"other").unwrap(), None, "different canonical");
    assert!(matches!(finished_batch_within(&disk, root, Some("src"), b"batch"),
        Err(FilesError::Refused { path, reason }) if path == Path::new("a") && reason == "outside the zone walls: a"
    ), "outside walls");
    disk.remove_file(&side).unwrap();
    assert_eq!(probe().unwrap(), None, "nothing there");
    disk.write_new(&side, b"later").unwrap();
    assert_eq!(probe().unwrap(), None, "changed since");
    disk.remove_file(&side).unwrap();
    disk.create_dir(&side).unwrap();
    assert!(matches!(probe(), Err(FilesError::Disk { path, action: "read", source })
        if path == Path::new("a") && source.kind() == ErrorKind::IsADirectory), "folder");
    disk.remove_dir(&side).unwrap();
    let outside = Path::new("/outside");
    disk.create_dir(outside).unwrap();
    disk.write_new(&outside.join("x"), b"new").unwrap();
    disk.symlink(outside, &root.join("d")).unwrap();
    record.files[0].path = "d/x".into();
    write_record(&disk, root, &record).unwrap();
    assert!(matches!(probe(), Err(FilesError::Refused { path, reason })
        if path == Path::new("d/x") && reason == "outside the repository root: d/x"), "outside root");
    disk.symlink(Path::new("target"), &side).unwrap();
    record.files[0] = RecordFile {
        op: RecordOp::Move, path: "before".into(), destination: Some("a".into()), link: Some("target".into()),
        old_content: None, old_hash: Some(hash_bytes(b"link:target")), new_hash: None,
    };
    write_record(&disk, root, &record).unwrap();
    let moved = Some(vec![
        FileChange { op: RecordOp::Move, path: "before".into(), destination: Some("a".into()),
            old_hash: Some(hash_bytes(b"link:target")), new_hash: None },
        FileChange { op: RecordOp::Move, path: "a".into(), destination: None,
            old_hash: None, new_hash: Some(hash_bytes(b"link:target")) },
    ]);
    assert_eq!(probe().unwrap(), moved, "dangling link");
    disk.write_new(&root.join("target"), b"content").unwrap();
    assert_eq!(probe().unwrap(), moved, "link");
    let relative = format!(".xiu/batches/{}.json", hash_bytes(b"batch"));
    disk.rename(&root.join(&relative), &root.join("held")).unwrap();
    disk.symlink(&root.join("held"), &root.join(&relative)).unwrap();
    assert!(matches!(probe(), Err(FilesError::Refused { path, reason })
        if path == Path::new(&relative) && reason == "is a symlink; a batch record is never followed"), "record symlink");
}
