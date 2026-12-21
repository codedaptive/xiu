// codechi:test zit
use crate::{create_atomic_within_on, Disk, FilesError, MemoryDisk};
use std::path::Path;

#[test]
fn create_atomic_within_on_cases() {
    let disk = MemoryDisk::new();
    let root = Path::new("/repo");
    disk.create_dir_all(root).unwrap();
    create_atomic_within_on(&disk, root, None, Path::new("new"), b"created").expect("new file");
    assert_eq!(disk.read(&root.join("new")).unwrap(), b"created", "new file");

    let file = root.join("existing");
    disk.write_new(&file, b"old").unwrap();
    assert!(matches!(create_atomic_within_on(&disk, root, None, Path::new("existing"), b"new"),
        Err(FilesError::Exists { path, folder: false }) if path == Path::new("existing")
    ), "existing file");
    assert_eq!(disk.read(&file).unwrap(), b"old", "existing file");

    let outside = Path::new("/outside");
    disk.create_dir(outside).unwrap();
    disk.symlink(outside, &root.join("d")).unwrap();
    for (label, walls, name, expected) in [
        ("outside root", None, "d/x", "outside the repository root: d/x"),
        ("outside walls", Some("src"), "a", "outside the zone walls: a"),
    ] {
        assert!(matches!(create_atomic_within_on(&disk, root, walls, Path::new(name), b"other"),
            Err(FilesError::Refused { path, reason }) if path == Path::new(name) && reason == expected
        ), "{label}");
    }
}
