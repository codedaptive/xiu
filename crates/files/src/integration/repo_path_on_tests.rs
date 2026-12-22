// codechi:test zit
use super::scratch_dir::ScratchDir;
use crate::{link_text_on, resolve_repo_parent_on, resolve_repo_path_on, RealDisk};
use std::fs;
use std::path::{Path, PathBuf};

fn canonical_dir(path: &Path) -> PathBuf {
    let canonical = fs::canonicalize(path).unwrap();
    #[cfg(windows)]
    {
        let text = canonical.to_str().unwrap();
        if let Some(share) = text.strip_prefix(r"\\?\UNC\") {
            return PathBuf::from(format!(r"\\{share}"));
        }
        return PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(text));
    }
    #[cfg(not(windows))]
    canonical
}

#[test]
fn resolve_repo_path_on_cases() {
    let repo = ScratchDir::new();
    fs::create_dir(repo.path().join("dir")).unwrap();
    fs::write(repo.path().join("dir/a.txt"), b"a").unwrap();
    #[cfg(unix)]
    let outside = ScratchDir::new();
    #[cfg(unix)]
    {
        fs::write(outside.path().join("a.txt"), b"outside").unwrap();
        std::os::unix::fs::symlink(outside.path().join("a.txt"), repo.path().join("away.txt")).unwrap();
    }
    let canonical_dir = canonical_dir(&repo.path().join("dir"));
    for (path, expected) in [
        ("dir/a.txt", Ok("a.txt")),
        ("dir/missing.txt", Ok("missing.txt")),
        #[cfg(unix)]
        ("away.txt", Err("`away.txt` leads out of the repository.")),
    ] {
        match (resolve_repo_path_on(&RealDisk, repo.path(), path), expected) {
            (Ok((relative, location)), Ok(name)) => {
                assert_eq!(relative, path, "{path}");
                assert_eq!(location, canonical_dir.join(name), "{path}");
                assert!(!location.to_string_lossy().starts_with(r"\\?\"), "{path}");
            }
            (Err(actual), Err(expected)) => assert_eq!(actual, expected, "{path}"),
            (actual, expected) => panic!("{path}: got {actual:?}, expected {expected:?}"),
        }
    }
}

#[test]
fn resolve_repo_parent_on_cases() {
    let repo = ScratchDir::new();
    fs::create_dir(repo.path().join("dir")).unwrap();
    fs::write(repo.path().join("dir/a.txt"), b"a").unwrap();
    #[cfg(unix)]
    let outside = ScratchDir::new();
    #[cfg(unix)]
    std::os::unix::fs::symlink(outside.path(), repo.path().join("away")).unwrap();
    let canonical_dir = canonical_dir(&repo.path().join("dir"));
    for (path, expected) in [
        ("dir/a.txt", Ok("a.txt")),
        #[cfg(unix)]
        ("away/a.txt", Err("`away/a.txt` leads out of the repository.")),
    ] {
        match (resolve_repo_parent_on(&RealDisk, repo.path(), path), expected) {
            (Ok((relative, location)), Ok(name)) => {
                assert_eq!(relative, path, "{path}");
                assert_eq!(location, canonical_dir.join(name), "{path}");
                assert!(!location.to_string_lossy().starts_with(r"\\?\"), "{path}");
            }
            (Err(actual), Err(expected)) => assert_eq!(actual, expected, "{path}"),
            (actual, expected) => panic!("{path}: got {actual:?}, expected {expected:?}"),
        }
    }
}

#[test]
fn link_text_on_cases() {
    let repo = ScratchDir::new();
    fs::write(repo.path().join("a.txt"), b"a").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink("a.txt", repo.path().join("link")).unwrap();
    for (path, expected) in [
        ("a.txt", None),
        #[cfg(unix)]
        ("link", Some(PathBuf::from("a.txt"))),
    ] {
        assert_eq!(link_text_on(&RealDisk, &repo.path().join(path), Path::new(path)).unwrap(), expected, "{path}");
    }
}
