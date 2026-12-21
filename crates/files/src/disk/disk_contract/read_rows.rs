use super::row::Row;
use crate::disk::Disk;
use std::io::ErrorKind;
use std::path::Path;

pub(super) fn read_rows() -> Vec<Row> {
    vec![
        ("read", false, read),
        ("read_link_target", true, read_link_target),
    ]
}

fn read(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("file"), b"hello\0disk").unwrap();
    assert_eq!(disk.read(&root.join("file")).unwrap(), b"hello\0disk");
    assert_eq!(disk.read(&root.join("missing")).unwrap_err().kind(), ErrorKind::NotFound);
}

fn read_link_target(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("file"), b"target bytes").unwrap();
    disk.symlink(Path::new("file"), &root.join("link")).unwrap();
    assert_eq!(disk.read(&root.join("link")).unwrap(), b"target bytes");
}
