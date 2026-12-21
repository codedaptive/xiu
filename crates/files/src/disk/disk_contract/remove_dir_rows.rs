use super::row::Row;
use crate::disk::Disk;
use std::io::ErrorKind;
use std::path::Path;

pub(super) fn remove_dir_rows() -> Vec<Row> {
    vec![
        ("remove_dir", false, remove_dir),
    ]
}

fn remove_dir(disk: &dyn Disk, root: &Path) {
    disk.create_dir(&root.join("empty")).unwrap();
    disk.create_dir(&root.join("nonempty")).unwrap();
    disk.write_new(&root.join("nonempty/file"), b"").unwrap();
    disk.remove_dir(&root.join("empty")).unwrap();
    assert_eq!(disk.metadata(&root.join("empty")).unwrap_err().kind(), ErrorKind::NotFound);
    assert!(disk.remove_dir(&root.join("nonempty")).is_err());
    assert_eq!(disk.remove_dir(&root.join("missing")).unwrap_err().kind(), ErrorKind::NotFound);
}
