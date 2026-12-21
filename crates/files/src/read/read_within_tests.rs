// codechi:test zut
use crate::disk::MemoryDisk;
use crate::{hash_bytes, read_within, CurrentFile, Disk, FilesError};
use std::path::Path;

#[test]
fn read_within_cases() {
    let disk = MemoryDisk::new();
    let root = Path::new("/repo");
    disk.create_dir(root).unwrap();
    disk.create_dir(&root.join("folder")).unwrap();
    disk.write_new(&root.join("file"), b"payload").unwrap();
    disk.symlink(Path::new("file"), &root.join("link")).unwrap();
    disk.symlink(Path::new("gone"), &root.join("dangling")).unwrap();
    let file = CurrentFile { bytes: b"payload".to_vec(), hash: hash_bytes(b"payload") };
    for (name, path, walls, expected) in [
        ("found", "file", None, Ok(Some(file.clone()))),
        ("nothing there", "gone", None, Ok(None)),
        ("link", "link", None, Ok(Some(file))),
        ("dangling link", "dangling", None, Ok(None)),
        ("outside root", "../x", None, Err("outside the repository root: ../x")),
        ("outside walls", "outside/a", Some("inside"), Err("outside the zone walls: outside/a")),
        ("folder", "folder", None, Err("is a folder")),
    ] {
        let actual = read_within(&disk, root, walls, Path::new(path)).map_err(|error| match error {
            FilesError::Refused { path: named, reason } => {
                assert_eq!(named, Path::new(path), "{name}");
                reason
            }
            other => panic!("{name}: {other:?}"),
        });
        assert_eq!(actual, expected.map_err(String::from), "{name}");
    }
}
