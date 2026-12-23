// codechi:test zit
use super::{Disk, EntryKind, MemoryDisk};
use std::io::ErrorKind;
use std::path::Path;

#[test]
fn fail_read_rows() {
    let a = Path::new("/repo/a.txt");
    let b = Path::new("/repo/b.txt");
    for kind in [ErrorKind::PermissionDenied, ErrorKind::Other] {
        let disk = MemoryDisk::new();
        disk.create_dir(Path::new("/repo")).unwrap();
        disk.write_new(a, b"old").unwrap();
        disk.write_new(b, b"b").unwrap();
        disk.fail_read(a, kind);
        assert_eq!(disk.read(a).unwrap_err().kind(), kind, "{kind:?}");
        for (name, result) in [("metadata", disk.metadata(a)), ("symlink_metadata", disk.symlink_metadata(a))] {
            let entry = result.expect(name);
            assert_eq!((entry.kind, entry.len), (EntryKind::File, 3), "{kind:?} {name}");
        }
        assert_eq!(disk.read(b).unwrap(), b"b", "{kind:?} other path");
    }
}
