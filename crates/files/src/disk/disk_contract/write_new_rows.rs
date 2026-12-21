use super::row::Row;
use crate::disk::Disk;
use std::io::ErrorKind;
use std::path::Path;

pub(super) fn write_new_rows() -> Vec<Row> {
    vec![
        ("write_new", false, write_new),
        ("write_new_links", true, write_new_links),
    ]
}

fn write_new(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("file"), b"original").unwrap();
    assert_eq!(disk.read(&root.join("file")).unwrap(), b"original");
    disk.create_dir(&root.join("dir")).unwrap();
    for name in ["file", "dir"] {
        assert_eq!(disk.write_new(&root.join(name), b"replacement").unwrap_err().kind(), ErrorKind::AlreadyExists);
    }
    assert_eq!(disk.read(&root.join("file")).unwrap(), b"original");
}

fn write_new_links(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("target"), b"original").unwrap();
    disk.symlink(Path::new("target"), &root.join("link")).unwrap();
    disk.symlink(Path::new("missing"), &root.join("dangling")).unwrap();
    for name in ["link", "dangling"] {
        assert_eq!(disk.write_new(&root.join(name), b"replacement").unwrap_err().kind(), ErrorKind::AlreadyExists);
    }
    assert_eq!(disk.read(&root.join("target")).unwrap(), b"original");
    assert_eq!(disk.metadata(&root.join("missing")).unwrap_err().kind(), ErrorKind::NotFound);
}
