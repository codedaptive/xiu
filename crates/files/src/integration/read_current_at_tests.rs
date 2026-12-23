// codechi:test zit
use super::scratch_dir::ScratchDir;
use crate::{read_current_at, FilesError, RefusedWhy};
use std::fs;
use std::path::Path;

#[test]
fn read_current_at_outcomes() {
    let dir = ScratchDir::new();
    fs::write(dir.path().join("abc"), b"abc").unwrap();
    fs::write(dir.path().join("empty"), b"").unwrap();
    fs::create_dir(dir.path().join("folder")).unwrap();
    fs::create_dir(dir.path().join("sub")).unwrap();
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("abc", dir.path().join("link")).unwrap();
        std::os::unix::fs::symlink("absent", dir.path().join("dangling")).unwrap();
    }
    let cases = [
        ("missing parent", Path::new("gone/abc").to_path_buf(), Ok(None)),
        #[cfg(unix)]
        ("link", Path::new("link").to_path_buf(), Ok(Some(b"abc".to_vec()))),
        #[cfg(unix)]
        ("dangling", Path::new("dangling").to_path_buf(), Ok(None)),
        ("non-empty", Path::new("abc").to_path_buf(), Ok(Some(b"abc".to_vec()))),
        ("empty", Path::new("empty").to_path_buf(), Ok(Some(b"".to_vec()))),
        ("missing", Path::new("absent").to_path_buf(), Ok(None)),
        ("folder", Path::new("folder").to_path_buf(), Err("read")),
        ("absolute", dir.path().join("abc"), Err("refused")),
        ("parent part", Path::new("sub/../abc").to_path_buf(), Err("refused")),
        ("empty path", Path::new("").to_path_buf(), Err("refused")),
        ("root itself", Path::new(".").to_path_buf(), Err("refused")),
        ("root by climbing back", Path::new("sub/..").to_path_buf(), Err("refused")),
    ];
    for (name, file, expected) in cases {
        let outcome = read_current_at(dir.path(), &file).map_err(|error| match error {
            FilesError::Disk { path, action, .. } => {
                assert_eq!(path, file, "{name}");
                action
            }
            FilesError::Refused { path, why: RefusedWhy::Other, .. } => {
                assert_eq!(path, file, "{name}");
                "refused"
            }
            other => panic!("{name}: unexpected error: {other:?}"),
        });
        assert_eq!(outcome, expected, "{name}");
    }
}
