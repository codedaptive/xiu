// codechi:test zut
use super::resolve_repo_parent;
use files::{Disk, MemoryDisk};
use std::path::Path;

#[test]
fn resolve_repo_parent_rows() {
    let disk = MemoryDisk::new();
    disk.create_dir_all(Path::new("/repo/a")).unwrap();
    disk.create_dir_all(Path::new("/outside")).unwrap();
    disk.symlink(Path::new("/outside"), Path::new("/repo/link")).unwrap();
    for (path, expected) in [
        ("a/b.rs", Ok(("a/b.rs", "/repo/a/b.rs"))),
        ("new/b.rs", Ok(("new/b.rs", "/repo/new/b.rs"))),
        ("link/b.rs", Err("`link/b.rs` leads out of the repository.")),
    ] {
        let result = resolve_repo_parent(&disk, Path::new("/repo"), path);
        assert_eq!(result, expected.map(|(name, target)| (name.into(), target.into())).map_err(String::from), "{path}");
    }
}
