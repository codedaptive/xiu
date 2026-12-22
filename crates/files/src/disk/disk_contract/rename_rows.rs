use super::row::Row;
use crate::disk::{Disk, EntryKind};
use std::io::ErrorKind;
use std::path::Path;

pub(super) fn rename_rows() -> Vec<Row> {
    vec![
        ("rename", false, rename),
        ("rename_folder", false, rename_folder),
        ("rename_onto_folder", false, rename_onto_folder),
        ("rename_link", true, rename_link),
        ("rename_onto_empty_folder", true, rename_onto_empty_folder),
    ]
}

fn rename_onto_empty_folder(disk: &dyn Disk, root: &Path) {
    let source = root.join("source");
    let folder = root.join("folder");
    disk.create_dir(&source).unwrap();
    disk.write_new(&source.join("child"), b"moved").unwrap();
    disk.create_dir(&folder).unwrap();
    disk.rename(&source, &folder).unwrap();
    assert_eq!(disk.read(&folder.join("child")).unwrap(), b"moved");
    assert_eq!(disk.metadata(&source).unwrap_err().kind(), ErrorKind::NotFound);
}

fn rename(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("source"), b"moved").unwrap();
    disk.write_new(&root.join("destination"), b"replaced").unwrap();
    disk.rename(&root.join("source"), &root.join("destination")).unwrap();
    assert_eq!(disk.read(&root.join("destination")).unwrap(), b"moved");
    assert_eq!(disk.metadata(&root.join("source")).unwrap_err().kind(), ErrorKind::NotFound);
    assert_eq!(disk.rename(&root.join("missing"), &root.join("other")).unwrap_err().kind(), ErrorKind::NotFound);
}

fn rename_folder(disk: &dyn Disk, root: &Path) {
    let source = root.join("source");
    let destination = root.join("destination");
    disk.create_dir(&source).unwrap();
    disk.write_new(&source.join("child"), b"moved").unwrap();
    disk.rename(&source, &destination).unwrap();
    assert_eq!(disk.read(&destination.join("child")).unwrap(), b"moved");
    assert_eq!(disk.metadata(&source).unwrap_err().kind(), ErrorKind::NotFound);
    assert_eq!(disk.read(&source.join("child")).unwrap_err().kind(), ErrorKind::NotFound);
}

fn rename_onto_folder(disk: &dyn Disk, root: &Path) {
    let source = root.join("source");
    let folder = root.join("folder");
    disk.write_new(&source, b"original").unwrap();
    disk.create_dir(&folder).unwrap();
    disk.write_new(&folder.join("child"), b"kept").unwrap();
    assert!(disk.rename(&source, &folder).is_err());
    assert_eq!(disk.read(&source).unwrap(), b"original");
    assert_eq!(disk.metadata(&folder).unwrap().kind, EntryKind::Dir);
    assert_eq!(disk.read(&folder.join("child")).unwrap(), b"kept");
}

fn rename_link(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("source"), b"moved").unwrap();
    disk.write_new(&root.join("target"), b"kept").unwrap();
    disk.symlink(Path::new("target"), &root.join("destination")).unwrap();
    disk.rename(&root.join("source"), &root.join("destination")).unwrap();
    assert_eq!(disk.symlink_metadata(&root.join("destination")).unwrap().kind, EntryKind::File);
    assert_eq!(disk.read(&root.join("destination")).unwrap(), b"moved");
    assert_eq!(disk.read(&root.join("target")).unwrap(), b"kept");
}
