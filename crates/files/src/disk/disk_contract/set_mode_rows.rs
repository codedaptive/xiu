use super::row::Row;
use crate::disk::Disk;
use std::path::Path;

pub(super) fn set_mode_rows() -> Vec<Row> {
    vec![
        ("set_mode", true, set_mode),
    ]
}

fn set_mode(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("file"), b"").unwrap();
    disk.set_mode(&root.join("file"), 0o640).unwrap();
    assert_eq!(disk.metadata(&root.join("file")).unwrap().mode, 0o640);
}
