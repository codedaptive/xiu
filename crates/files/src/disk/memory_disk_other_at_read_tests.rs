// codechi:test zit
use super::{Disk, EntryKind, MemoryDisk};
use std::path::Path;

#[test]
fn other_at_read_rows() {
    let disk = MemoryDisk::new();
    let root = Path::new("/repo");
    let note = Path::new("/repo/note.txt");
    let relative = Path::new("note.txt");
    disk.create_dir(root).unwrap();
    disk.write_new(note, b"old").unwrap();
    disk.write_new(Path::new("/repo/b.txt"), b"b").unwrap();
    disk.other_at_read(note);

    assert_eq!(disk.symlink_metadata(note).expect("symlink_metadata").kind, EntryKind::File, "symlink_metadata");
    assert_eq!(disk.metadata(note).expect("metadata").kind, EntryKind::Other, "metadata");
    crate::check_target_on(&disk, root, None, relative, crate::TargetOp::Write).expect("write check passes");
    assert!(matches!(
        crate::read_current_at_on(&disk, root, relative),
        Err(crate::FilesError::Refused { path, reason, why: crate::RefusedWhy::NotRegularFile }) if path == relative && reason == "is not a regular file"
    ), "read refused");
    assert_eq!(
        crate::read_current_at_on(&disk, root, Path::new("b.txt")).expect("other path"),
        Some(b"b".to_vec()), "other path"
    );
}
