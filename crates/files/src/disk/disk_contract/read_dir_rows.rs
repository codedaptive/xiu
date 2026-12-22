use super::row::Row;
use crate::disk::Disk;
use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::Path;

pub(super) fn read_dir_rows() -> Vec<Row> {
    vec![
        ("read_dir", false, read_dir),
        ("read_dir_link", true, read_dir_link),
    ]
}

fn read_dir(disk: &dyn Disk, root: &Path) {
    disk.write_new(&root.join("z"), b"").unwrap();
    disk.create_dir(&root.join("a")).unwrap();
    let mut names = disk.read_dir(root).unwrap();
    names.sort();
    assert_eq!(names, vec![OsString::from("a"), OsString::from("z")]);
    assert_eq!(disk.read_dir(&root.join("missing")).unwrap_err().kind(), ErrorKind::NotFound);
}

fn read_dir_link(disk: &dyn Disk, root: &Path) {
    disk.symlink(Path::new("missing"), &root.join("dangling")).unwrap();
    assert_eq!(disk.read_dir(root).unwrap(), vec![OsString::from("dangling")]);
}
