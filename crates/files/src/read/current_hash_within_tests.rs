// codechi:test zit
use crate::disk::MemoryDisk;
use crate::{hash_bytes, current_hash_within, link_hash, Disk, FilesError};
use crate::RefusedWhy;
use std::path::Path;

#[test]
fn current_hash_within_cases() {
    let disk = MemoryDisk::new();
    let root = Path::new("/repo");
    disk.create_dir(root).unwrap();
    disk.create_dir(&root.join("folder")).unwrap();
    disk.write_new(&root.join("file"), b"payload").unwrap();
    disk.symlink(Path::new("file"), &root.join("link")).unwrap();
    disk.symlink(Path::new("gone"), &root.join("dangling")).unwrap();
    let file = hash_bytes(b"payload");
    for (name, path, walls, expected) in [
        ("found", "file", None, Ok(Some(file))),
        ("nothing there", "gone", None, Ok(None)),
        ("link", "link", None, Ok(Some(link_hash(Path::new("file"))))),
        ("dangling link", "dangling", None, Ok(Some(link_hash(Path::new("gone"))))),
        ("outside root", "../x", None, Err(("outside the repository root: ../x", RefusedWhy::OutsideRoot))),
        ("outside walls", "outside/a", Some("inside"), Err(("outside the zone walls: outside/a", RefusedWhy::OutsideWalls))),
        ("folder", "folder", None, Err(("is a folder", RefusedWhy::Other))),
    ] {
        let actual = current_hash_within(&disk, root, walls, Path::new(path)).map_err(|error| match error {
            FilesError::Refused { path: named, reason, why } => {
                assert_eq!(named, Path::new(path), "{name}");
                (reason, why)
            }
            other => panic!("{name}: {other:?}"),
        });
        assert_eq!(actual, expected.map_err(|(reason, why)| (reason.to_string(), why)), "{name}");
    }
}
