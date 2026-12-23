// codechi:test zit
use crate::{check_target_on, Disk, FilesError, MemoryDisk, RefusedWhy, TargetOp};
use std::io::ErrorKind;
use std::path::Path;

#[test]
fn check_target_on_cases() {
    use TargetOp::{Create, Delete, Write};
    #[derive(Clone, Copy, Debug)]
    enum Answer { Allowed, Exists(&'static str), Missing, Refused(&'static str, RefusedWhy) }
    use Answer::*;

    let disk = MemoryDisk::new();
    let root = Path::new("/repo");
    disk.create_dir_all(&root.join("in")).unwrap();
    disk.create_dir(&root.join("out")).unwrap();
    disk.write_new(&root.join("in/plain"), b"old").unwrap();
    disk.symlink(Path::new("missing"), &root.join("in/link")).unwrap();
    disk.symlink(Path::new("missing"), &root.join("in/gone")).unwrap();
    for (name, path, walls, answers) in [
        ("plain file", "/repo/in/plain", Some("in"), [Allowed, Exists(" already exists"), Allowed]),
        ("new file", "in/new", Some("in"), [Allowed, Allowed, Missing]),
        ("outside walls", "out/new", Some("in"), [Refused("outside the zone walls: out/new", RefusedWhy::OutsideWalls); 3]),
        ("above root", "../new", None, [Refused("outside the repository root: ../new", RefusedWhy::OutsideRoot); 3]),
        ("dangling link", "in/link", None, [Refused("is a dangling symlink", RefusedWhy::Link), Exists(" already exists"), Allowed]),
        ("dangling parent", "in/gone/new", None, [Refused("is under a dangling symlink: in/gone", RefusedWhy::Link); 3]),
    ] {
        let path = Path::new(path);
        for (op, expected) in [Write, Create, Delete].into_iter().zip(answers) {
            let result = check_target_on(&disk, root, walls, path, op);
            match (&result, expected) {
                (Ok(()), Allowed) => {}
                (Err(FilesError::Missing { path: at }), Missing) => assert_eq!(at, path, "{name} {op:?}"),
                (Err(error @ FilesError::Exists { path: at, .. }), Exists(suffix)) => {
                    assert_eq!(at, path, "{name} {op:?}");
                    assert_eq!(error.to_string(), format!("{}{suffix}", path.display()), "{name} {op:?}");
                }
                (Err(FilesError::Refused { path: at, reason, why }), Refused(want, expected_why)) => {
                    assert_eq!(at, path, "{name} {op:?}");
                    assert_eq!(*why, expected_why, "{name} {op:?}");
                    assert_eq!(reason, want, "{name} {op:?}");
                }
                _ => panic!("{name} {op:?}: expected {expected:?}, got {result:?}"),
            }
            assert_eq!(disk.symlink_metadata(&root.join("in/new")).unwrap_err().kind(), ErrorKind::NotFound, "{name} {op:?}");
            assert_eq!(disk.read(&root.join("in/plain")).unwrap(), b"old", "{name} {op:?}");
            assert_eq!(disk.read_link(&root.join("in/link")).unwrap(), Path::new("missing"), "{name} {op:?}");
        }
    }
}
