// codechi:test zit
use super::canonical_repo;
use crate::{Disk, MemoryDisk};
use std::path::{Path, PathBuf};

#[test]
fn canonical_repo_cases() {
    let disk = MemoryDisk::new();
    disk.create_dir(Path::new("/repo")).unwrap();

    for (input, expected) in [
        ("/repo", Ok(PathBuf::from("/repo"))),
        (
            "/absent",
            Err("The repository /absent cannot be read: entity not found.".to_owned()),
        ),
    ] {
        assert_eq!(canonical_repo(&disk, Path::new(input)), expected, "{input}");
    }
}
