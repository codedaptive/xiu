use super::row::Row;
use crate::disk::{Disk, EntryKind};
use std::io::ErrorKind;
use std::path::Path;

pub(super) fn symlink_metadata_rows() -> Vec<Row> {
    vec![
        ("symlink_metadata", false, symlink_metadata),
        ("symlink_metadata_links", true, symlink_metadata_links),
    ]
}

fn symlink_metadata(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("file"), b"").unwrap();
    disk.create_dir(&root.join("dir")).unwrap();
    assert_eq!(disk.symlink_metadata(&root.join("file")).unwrap().kind, EntryKind::File);
    assert_eq!(disk.symlink_metadata(&root.join("dir")).unwrap().kind, EntryKind::Dir);
    assert_eq!(disk.symlink_metadata(&root.join("missing")).unwrap_err().kind(), ErrorKind::NotFound);
}

fn symlink_metadata_links(disk: &dyn Disk, root: &Path) {
    disk.create_dir(&root.join("dir")).unwrap();
    disk.symlink(Path::new("dir"), &root.join("link")).unwrap();
    assert_eq!(disk.symlink_metadata(&root.join("link")).unwrap().kind, EntryKind::Symlink);
}
