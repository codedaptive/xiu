// codechi:test zit
use super::{Disk, EntryKind, MemoryDisk};
use std::io::ErrorKind;
use std::path::Path;

#[test]
fn create_other_rows() {
    let disk = MemoryDisk::new();
    disk.create_dir(Path::new("/repo")).unwrap();
    let path = Path::new("/repo/sock");
    disk.create_other(path).expect("create other");
    for (name, result) in [
        ("metadata", disk.metadata(path)),
        ("symlink_metadata", disk.symlink_metadata(path)),
    ] {
        let entry = result.expect(name);
        assert_eq!((entry.kind, entry.len), (EntryKind::Other, 0), "{name}");
    }
    assert_eq!(disk.read(path).unwrap_err().kind(), ErrorKind::InvalidInput, "read");
    assert_eq!(disk.append(path, b"x").unwrap_err().kind(), ErrorKind::InvalidInput, "append");
    assert_eq!(disk.create_other(path).unwrap_err().kind(), ErrorKind::AlreadyExists, "duplicate");
    disk.remove_file(path).expect("remove other");
    assert_eq!(disk.symlink_metadata(path).unwrap_err().kind(), ErrorKind::NotFound, "removed");
}
