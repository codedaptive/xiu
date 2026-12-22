use super::row::Row;
use crate::disk::{Disk, EntryKind};
use std::path::Path;

pub(super) fn create_dir_all_rows() -> Vec<Row> {
    vec![
        ("create_dir_all", false, create_dir_all),
    ]
}

fn create_dir_all(disk: &dyn Disk, root: &Path) {
    disk.create_dir_all(&root.join("a/b/c")).unwrap();
    assert_eq!(disk.metadata(&root.join("a/b/c")).unwrap().kind, EntryKind::Dir);
    assert!(disk.create_dir_all(&root.join("a/b/c")).is_ok());
}
