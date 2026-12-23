// codechi:test zit
use crate::{write_atomic_within_on, Disk, FilesError, MemoryDisk};
use std::io::ErrorKind;
use std::path::Path;

#[test]
fn write_atomic_within_on_cases() {
    let disk = MemoryDisk::new();
    let root = Path::new("/repo");
    disk.create_dir_all(root).unwrap();
    let file = root.join("a");
    disk.write_new(&file, b"original").unwrap();
    write_atomic_within_on(&disk, root, None, Path::new("a"), b"new").expect("replace existing");
    assert_eq!(disk.read(&file).unwrap(), b"new", "replace existing");

    let outside = Path::new("/outside");
    disk.create_dir(outside).unwrap();
    disk.symlink(outside, &root.join("d")).unwrap();
    for (label, walls, name, expected, target, folder, held) in [
        ("outside root", None, "d/x", "outside the repository root: d/x", "/outside/x", "/outside", None),
        ("outside walls", Some("src"), "a", "outside the zone walls: a", "/repo/a", "/repo", Some(b"new".as_slice())),
    ] {
        let before = disk.read_dir(Path::new(folder)).unwrap();
        assert!(matches!(write_atomic_within_on(&disk, root, walls, Path::new(name), b"other"),
            Err(FilesError::Refused { path, reason, .. }) if path == Path::new(name) && reason == expected
        ), "{label}");
        assert_eq!(disk.read_dir(Path::new(folder)).unwrap(), before, "{label}");
        match held {
            Some(contents) => assert_eq!(disk.read(Path::new(target)).unwrap(), contents, "{label}"),
            None => assert_eq!(disk.symlink_metadata(Path::new(target)).unwrap_err().kind(), ErrorKind::NotFound, "{label}"),
        }
    }
}
