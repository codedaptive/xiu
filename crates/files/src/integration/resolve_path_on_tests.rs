// codechi:test zit
use crate::{resolve_path_on, Disk, FilesError, MemoryDisk};
use std::path::Path;

#[test]
fn resolve_path_on_cases() {
    let disk = MemoryDisk::new();
    let root = Path::new("/r");
    disk.create_dir_all(Path::new("/r/in")).unwrap();
    disk.create_dir_all(Path::new("/o")).unwrap();
    disk.write_new(Path::new("/r/in/target"), b"file").unwrap();
    disk.symlink(Path::new("target"), Path::new("/r/in/link")).unwrap();
    disk.symlink(Path::new("missing"), Path::new("/r/in/gone")).unwrap();
    disk.symlink(Path::new("/o"), Path::new("/r/in/away")).unwrap();

    for (label, path, follow, expected) in [
        ("link followed", "in/link", true, Ok("/r/in/target")),
        ("link not followed", "in/link", false, Ok("/r/in/link")),
        ("dangling with follow", "in/gone", true, Err("is a dangling symlink")),
        ("followed outside root", "in/away", true, Err("outside the repository root: in/away")),
        ("climb outside root", "../x", true, Err("outside the repository root: ../x")),
    ] {
        let actual = resolve_path_on(&disk, root, None, Path::new(path), follow);
        match (actual, expected) {
            (Ok(actual), Ok(expected)) => assert_eq!(actual, Path::new(expected), "{label}"),
            (Err(FilesError::Refused { path: actual, reason, .. }), Err(expected)) => {
                assert_eq!(actual, Path::new(path), "{label}");
                assert_eq!(reason, expected, "{label}");
            }
            (actual, expected) => panic!("{label}: got {actual:?}, expected {expected:?}"),
        }
    }
}
