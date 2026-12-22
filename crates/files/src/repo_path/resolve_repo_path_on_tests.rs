// codechi:test zit
use super::resolve_repo_path_on;
use crate::{Disk, MemoryDisk};
use std::path::Path;

#[test]
fn resolve_repo_path_on_cases() {
    let disk = MemoryDisk::new();
    let repo = Path::new("/repo");
    disk.create_dir(repo).unwrap();
    disk.write_new(&repo.join("file"), b"data").unwrap();
    disk.write_new(Path::new("/other"), b"outside").unwrap();
    disk.symlink(Path::new("/other"), &repo.join("away")).unwrap();
    disk.symlink(Path::new("gone"), &repo.join("x")).unwrap();
    for (path, expected) in [
        ("./file", Ok(("file", "/repo/file"))),
        ("missing", Ok(("missing", "/repo/missing"))),
        ("x/new", Ok(("x/new", "/repo/x/new"))),
        ("../a", Err("`../a` leads out of the repository.")),
        ("/a", Err("`/a` is an absolute path; give a file path relative to the repository.")),
        ("away", Err("`away` leads out of the repository.")),
        ("x", Err("`x` is a link that cannot be resolved.")),
    ] {
        let actual = resolve_repo_path_on(&disk, repo, path);
        assert_eq!(actual, expected.map(|(name, target)| (name.into(), target.into())).map_err(String::from), "{path}");
    }
    let error = resolve_repo_path_on(&disk, Path::new("/absent"), "file").unwrap_err();
    assert!(error.starts_with("The repository /absent cannot be read: "), "{error}");
    assert!(error.ends_with('.'), "{error}");
}
