use super::row::Row;
use crate::disk::Disk;
use std::io::ErrorKind;
use std::path::Path;

pub(super) fn create_dir_rows() -> Vec<Row> {
    vec![
        ("create_dir", false, create_dir),
        ("create_dir_links", true, create_dir_links),
    ]
}

fn create_dir(disk: &dyn Disk, root: &Path) {
    disk.create_dir(&root.join("dir")).unwrap();
    disk.write_new(&root.join("file"), b"").unwrap();
    for name in ["dir", "file"] {
        assert_eq!(disk.create_dir(&root.join(name)).unwrap_err().kind(), ErrorKind::AlreadyExists);
    }
    assert_eq!(disk.create_dir(&root.join("missing/child")).unwrap_err().kind(), ErrorKind::NotFound);
}

fn create_dir_links(disk: &dyn Disk, root: &Path) {
    disk.create_dir(&root.join("dir")).unwrap();
    disk.symlink(Path::new("dir"), &root.join("link")).unwrap();
    disk.symlink(Path::new("missing"), &root.join("dangling")).unwrap();
    for name in ["link", "dangling"] {
        assert_eq!(disk.create_dir(&root.join(name)).unwrap_err().kind(), ErrorKind::AlreadyExists);
    }
}
