use super::row::Row;
use crate::disk::{Disk, EntryKind};
use std::io::ErrorKind;
use std::path::Path;

pub(super) fn symlink_rows() -> Vec<Row> {
    vec![
        ("symlink", true, symlink),
    ]
}

fn symlink(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("file"), b"").unwrap();
    disk.symlink(Path::new("missing"), &root.join("dangling")).unwrap();
    assert_eq!(disk.symlink_metadata(&root.join("dangling")).unwrap().kind, EntryKind::Symlink);
    for name in ["file", "dangling"] {
        assert_eq!(disk.symlink(Path::new("target"), &root.join(name)).unwrap_err().kind(), ErrorKind::AlreadyExists);
    }
}
