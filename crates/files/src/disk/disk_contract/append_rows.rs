use super::row::Row;
use crate::disk::Disk;
use std::io::ErrorKind;
use std::path::Path;

pub(super) fn append_rows() -> Vec<Row> {
    vec![
        ("append_creates", false, append_creates),
        ("append_extends", false, append_extends),
        ("append_folder", false, append_folder),
        ("append_shares", false, append_shares),
        ("append_symlink", true, append_symlink),
        ("append_dangling", true, append_dangling),
    ]
}

fn append_creates(disk: &dyn Disk, root: &Path) {
    let file = root.join("file");
    disk.append(&file, b"two").unwrap();
    assert_eq!(disk.read(&file).unwrap(), b"two");
}

fn append_extends(disk: &dyn Disk, root: &Path) {
    let file = root.join("file");
    disk.write_new(&file, b"one").unwrap();
    disk.append(&file, b"two").unwrap();
    assert_eq!(disk.read(&file).unwrap(), b"onetwo");
}

fn append_folder(disk: &dyn Disk, root: &Path) {
    let folder = root.join("folder");
    disk.create_dir(&folder).unwrap();
    assert!(disk.append(&folder, b"two").is_err());
}

fn append_shares(disk: &dyn Disk, root: &Path) {
    let source = root.join("source");
    let link = root.join("link");
    disk.write_new(&source, b"one").unwrap();
    disk.hard_link(&source, &link).unwrap();
    disk.append(&link, b"two").unwrap();
    assert_eq!(disk.read(&source).unwrap(), b"onetwo");
}

fn append_symlink(disk: &dyn Disk, root: &Path) {
    let target = root.join("target");
    let link = root.join("link");
    disk.write_new(&target, b"one").unwrap();
    disk.symlink(Path::new("target"), &link).unwrap();
    assert_eq!(disk.append(&link, b"two").unwrap_err().kind(), ErrorKind::InvalidInput);
    assert_eq!(disk.read(&target).unwrap(), b"one");
}

fn append_dangling(disk: &dyn Disk, root: &Path) {
    let link = root.join("dangling");
    disk.symlink(Path::new("missing"), &link).unwrap();
    assert_eq!(disk.append(&link, b"two").unwrap_err().kind(), ErrorKind::InvalidInput);
    assert_eq!(disk.metadata(&root.join("missing")).unwrap_err().kind(), ErrorKind::NotFound);
}
