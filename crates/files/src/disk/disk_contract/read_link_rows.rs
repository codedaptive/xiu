use super::row::Row;
use crate::disk::Disk;
use std::path::Path;

pub(super) fn read_link_rows() -> Vec<Row> {
    vec![
        ("read_link", true, read_link),
    ]
}

fn read_link(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("file"), b"").unwrap();
    disk.symlink(Path::new("../relative/target"), &root.join("link")).unwrap();
    assert_eq!(disk.read_link(&root.join("link")).unwrap(), Path::new("../relative/target"));
    assert!(disk.read_link(&root.join("file")).is_err());
}
