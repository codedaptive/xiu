use super::row::Row;
use crate::disk::Disk;
use std::io::ErrorKind;
use std::path::Path;

pub(super) fn hard_link_rows() -> Vec<Row> {
    vec![
        ("hard_link", false, hard_link),
        ("hard_link_shares", false, hard_link_shares),
        ("hard_link_dangling", true, hard_link_dangling),
    ]
}

fn hard_link(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("source"), b"linked").unwrap();
    disk.hard_link(&root.join("source"), &root.join("link")).unwrap();
    assert_eq!(disk.read(&root.join("link")).unwrap(), b"linked");
    assert_eq!(disk.hard_link(&root.join("source"), &root.join("link")).unwrap_err().kind(), ErrorKind::AlreadyExists);
}

fn hard_link_shares(disk: &dyn Disk, root: &Path) {
    let source = root.join("source");
    let link = root.join("link");
    disk.write_new(&source, b"linked").unwrap();
    disk.hard_link(&source, &link).unwrap();
    disk.set_mode(&link, 0o444).unwrap();
    assert_eq!(disk.metadata(&source).unwrap().mode, 0o444, "hard_link_shares");
    disk.set_mode(&source, 0o644).unwrap();
    assert_eq!(disk.metadata(&link).unwrap().mode, 0o644, "hard_link_shares");
}

fn hard_link_dangling(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("source"), b"").unwrap();
    disk.symlink(Path::new("missing"), &root.join("dangling")).unwrap();
    assert_eq!(disk.hard_link(&root.join("source"), &root.join("dangling")).unwrap_err().kind(), ErrorKind::AlreadyExists);
}
