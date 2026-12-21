use super::row::Row;
use crate::disk::Disk;
use std::io::ErrorKind;
use std::path::Path;

pub(super) fn canonicalize_rows() -> Vec<Row> {
    vec![
        ("canonicalize", false, canonicalize),
        ("canonicalize_links", true, canonicalize_links),
        ("canonicalize_no_search", true, canonicalize_no_search),
    ]
}

fn canonicalize(disk: &dyn Disk, root: &Path) {
    assert_eq!(disk.canonicalize(&root.join("missing")).unwrap_err().kind(), ErrorKind::NotFound);
}

fn canonicalize_links(disk: &dyn Disk, root: &Path) {
    disk.create_dir_all(&root.join("x/y")).unwrap();
    disk.symlink(Path::new("x/y"), &root.join("l")).unwrap();
    disk.symlink(Path::new("missing"), &root.join("dangling")).unwrap();
    disk.symlink(Path::new("b"), &root.join("a")).unwrap();
    disk.symlink(Path::new("a"), &root.join("b")).unwrap();
    assert_eq!(disk.canonicalize(&root.join("l/..")).unwrap(), root.join("x"));
    assert!(disk.canonicalize(&root.join("dangling")).is_err());
    assert!(disk.canonicalize(&root.join("a")).is_err());
}

fn canonicalize_no_search(disk: &dyn Disk, root: &Path) {
    disk.create_dir(&root.join("locked")).unwrap();
    disk.write_new(&root.join("locked/file"), b"").unwrap();
    disk.set_mode(&root.join("locked"), 0o000).unwrap();
    let result = disk.canonicalize(&root.join("locked/file"));
    disk.set_mode(&root.join("locked"), 0o700).unwrap();
    assert_eq!(
        result.expect_err("needs a non-root user: root ignores search permission").kind(),
        ErrorKind::PermissionDenied
    );
}
