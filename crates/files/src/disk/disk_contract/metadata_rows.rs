use super::row::Row;
use crate::disk::{Disk, EntryKind};
use std::io::ErrorKind;
use std::path::Path;

pub(super) fn metadata_rows() -> Vec<Row> {
    vec![
        ("metadata_links", true, metadata_links),
        ("metadata_len", false, metadata_len),
        ("metadata_link_len", true, metadata_link_len),
    ]
}

fn metadata_len(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("empty"), b"").unwrap();
    assert_eq!(disk.metadata(&root.join("empty")).unwrap().len, 0);
    disk.write_new(&root.join("file"), b"hello").unwrap();
    assert_eq!(disk.metadata(&root.join("file")).unwrap().len, 5);
    disk.append(&root.join("file"), b"abc").unwrap();
    assert_eq!(disk.metadata(&root.join("file")).unwrap().len, 8);
}

fn metadata_link_len(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("file"), b"hello").unwrap();
    disk.symlink(Path::new("file"), &root.join("file_link")).unwrap();
    assert_eq!(disk.metadata(&root.join("file_link")).unwrap().len, 5);
}

fn metadata_links(disk: &dyn Disk, root: &Path) {
    disk.create_dir(&root.join("dir")).unwrap();
    disk.write_new(&root.join("file"), b"").unwrap();
    for (text, name) in [("dir", "dir_link"), ("file", "file_link"), ("missing", "dangling")] {
        disk.symlink(Path::new(text), &root.join(name)).unwrap();
    }
    assert_eq!(disk.metadata(&root.join("dir_link")).unwrap().kind, EntryKind::Dir);
    assert_eq!(disk.metadata(&root.join("file_link")).unwrap().kind, EntryKind::File);
    assert_eq!(disk.metadata(&root.join("dangling")).unwrap_err().kind(), ErrorKind::NotFound);
    disk.set_mode(&root.join("file"), 0o640).unwrap();
    assert_eq!(disk.metadata(&root.join("file_link")).unwrap().mode, 0o640);
}
