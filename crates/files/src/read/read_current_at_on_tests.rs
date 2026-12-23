// codechi:test zit
use crate::{read_current_at_on, Disk, FilesError, MemoryDisk};
use crate::RefusedWhy;
use std::path::Path;

#[test]
fn read_current_at_on_cases() {
    let disk = MemoryDisk::new();
    let root = Path::new("/repo");
    disk.create_dir(root).unwrap();
    disk.create_dir(&root.join("folder")).unwrap();
    disk.create_dir(&root.join("sub")).unwrap();
    disk.write_new(&root.join("abc"), b"abc").unwrap();
    disk.write_new(&root.join("empty"), b"").unwrap();
    disk.symlink(Path::new("abc"), &root.join("link")).unwrap();
    disk.symlink(Path::new("absent"), &root.join("dangling")).unwrap();
    for (name, path, expected) in [
        ("missing parent", "gone/abc", Ok(None)),
        ("link", "link", Ok(Some(b"abc".to_vec()))),
        ("dangling", "dangling", Ok(None)),
        ("non-empty", "abc", Ok(Some(b"abc".to_vec()))),
        ("empty", "empty", Ok(Some(b"".to_vec()))),
        ("missing", "absent", Ok(None)),
        ("folder", "folder", Err("read")),
        ("absolute", "/repo/abc", Err("refused")),
        ("parent part", "sub/../abc", Err("refused")),
        ("empty path", "", Err("refused")),
        ("root itself", ".", Err("refused")),
        ("root by climbing back", "sub/..", Err("refused")),
    ] {
        let path = Path::new(path);
        let actual = read_current_at_on(&disk, root, path).map_err(|error| match error {
            FilesError::Disk { path: at, action, .. } => {
                assert_eq!(at, path, "{name}");
                action
            }
            FilesError::Refused { path: at, why: RefusedWhy::Other, .. } => {
                assert_eq!(at, path, "{name}");
                "refused"
            }
            other => panic!("{name}: unexpected error: {other:?}"),
        });
        assert_eq!(actual, expected, "{name}");
    }
}
