// codechi:test zit
use super::resolve_repo_parent_on;
use crate::{Disk, MemoryDisk};
use std::path::Path;

#[test]
fn resolve_repo_parent_on_cases() {
    let disk = MemoryDisk::new();
    let repo = Path::new("/repo");
    disk.create_dir_all(&repo.join("dir")).unwrap();
    disk.write_new(&repo.join("dir/file"), b"data").unwrap();
    disk.symlink(Path::new("dir"), &repo.join("alias")).unwrap();
    disk.symlink(Path::new("/"), &repo.join("away")).unwrap();
    for (path, expected) in [
        ("./dir/file", Ok(("dir/file", "/repo/dir/file"))),
        ("alias/new", Ok(("alias/new", "/repo/dir/new"))),
        ("missing/new", Ok(("missing/new", "/repo/missing/new"))),
        ("../a", Err("`../a` leads out of the repository.")),
        ("/a", Err("`/a` is an absolute path; give a file path relative to the repository.")),
        ("away/a", Err("`away/a` leads out of the repository.")),
    ] {
        let actual = resolve_repo_parent_on(&disk, repo, path);
        assert_eq!(actual, expected.map(|(name, target)| (name.into(), target.into())).map_err(String::from), "{path}");
    }
    let error = resolve_repo_parent_on(&disk, Path::new("/absent"), "file").unwrap_err();
    assert!(error.starts_with("The repository /absent cannot be read: "), "{error}");
    assert!(error.ends_with('.'), "{error}");
}
