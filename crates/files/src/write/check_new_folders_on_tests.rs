// codechi:test zit
use crate::{check_new_folders_on, Disk, FilesError, MemoryDisk};
use std::path::Path;

#[test]
fn check_new_folders_on_cases() {
    let root = Path::new("/repo");
    for (name, walls, path, parent_is_file, refusal) in [
        ("folder above walls", "in/x/y", "in/x/y/a/new", false, Some("outside the zone walls: in/x")),
        ("folder inside walls", "in", "in/x/new", false, None),
        ("nothing missing", "in", "in/new", false, None),
        ("file among parents", "in/x/y", "in/x/y/new", true, None),
    ] {
        let disk = MemoryDisk::new();
        disk.create_dir_all(&root.join("in")).unwrap();
        if parent_is_file {
            disk.write_new(&root.join("in/x"), b"existing file").unwrap();
        }
        let result = check_new_folders_on(&disk, root, Some(walls), Path::new(path));
        match (result, refusal) {
            (Ok(()), None) => {}
            (Err(FilesError::Refused { path: at, reason, why: crate::RefusedWhy::OutsideWalls }), Some(expected)) => {
                assert_eq!(at, Path::new(path), "{name}: refusal path");
                assert_eq!(reason, expected, "{name}: refusal reason");
            }
            (actual, expected) => panic!("{name}: expected {expected:?}, got {actual:?}"),
        }
        assert_eq!(disk.read_dir(root).unwrap(), ["in"], "{name}: root changed");
        let entries = disk.read_dir(&root.join("in")).unwrap();
        if parent_is_file {
            assert_eq!(entries, ["x"], "{name}: in changed");
            assert_eq!(disk.read(&root.join("in/x")).unwrap(), b"existing file", "{name}");
        } else {
            assert!(entries.is_empty(), "{name}: in changed: {entries:?}");
        }
    }
}
