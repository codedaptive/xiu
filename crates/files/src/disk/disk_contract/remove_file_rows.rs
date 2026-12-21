use super::row::Row;
use crate::disk::Disk;
use std::io::ErrorKind;
use std::path::Path;

pub(super) fn remove_file_rows() -> Vec<Row> {
    vec![
        ("remove_file", false, remove_file),
        ("remove_file_link", true, remove_file_link),
    ]
}

fn remove_file(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("file"), b"").unwrap();
    disk.remove_file(&root.join("file")).unwrap();
    assert_eq!(disk.metadata(&root.join("file")).unwrap_err().kind(), ErrorKind::NotFound);
    assert_eq!(disk.remove_file(&root.join("missing")).unwrap_err().kind(), ErrorKind::NotFound);
}

fn remove_file_link(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("target"), b"kept").unwrap();
    disk.symlink(Path::new("target"), &root.join("link")).unwrap();
    disk.remove_file(&root.join("link")).unwrap();
    assert_eq!(disk.symlink_metadata(&root.join("link")).unwrap_err().kind(), ErrorKind::NotFound);
    assert_eq!(disk.read(&root.join("target")).unwrap(), b"kept");
}
