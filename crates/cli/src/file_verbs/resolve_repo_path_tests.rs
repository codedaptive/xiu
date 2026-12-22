// codechi:test zut
use super::resolve_repo_path;
use files::{Disk, MemoryDisk};
use std::path::Path;

#[test]
fn resolve_repo_path_rows() {
    let disk = MemoryDisk::new();
    disk.create_dir_all(Path::new("/repo/a")).unwrap();
    disk.write_new(Path::new("/repo/a/b.rs"), b"").unwrap();
    disk.write_new(Path::new("/outside"), b"").unwrap();
    disk.symlink(Path::new("/outside"), Path::new("/repo/link")).unwrap();
    for (path, expected) in [
        ("a/b.rs", Ok(("a/b.rs", "/repo/a/b.rs"))),
        ("a/new.rs", Ok(("a/new.rs", "/repo/a/new.rs"))),
        ("link", Err("`link` leads out of the repository.")),
    ] {
        let result = resolve_repo_path(&disk, Path::new("/repo"), path);
        assert_eq!(result, expected.map(|(name, target)| (name.into(), target.into())).map_err(String::from), "{path}");
    }
    let error = resolve_repo_path(&disk, Path::new("/nope"), "a/b.rs").unwrap_err();
    assert!(error.starts_with("The repository /nope cannot be read"), "{error}");
}
