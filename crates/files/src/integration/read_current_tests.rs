// codechi:test zit
//! read_current on files, a missing path and a path that cannot be read as a file.

use super::scratch_dir_tests::ScratchDir;
use crate::{read_current, FilesError};
use std::fs;

#[test]
fn read_current_outcomes() {
    let dir = ScratchDir::new();
    fs::write(dir.path().join("abc"), b"abc").unwrap();
    fs::write(dir.path().join("empty"), b"").unwrap();
    fs::create_dir(dir.path().join("folder")).unwrap();
    let cases = [
        ("non-empty", "abc", Ok(Some(b"abc".to_vec()))),
        ("empty", "empty", Ok(Some(b"".to_vec()))),
        ("missing", "absent", Ok(None)),
        ("folder", "folder", Err("read")),
    ];
    for (name, file, expected) in cases {
        let path = dir.path().join(file);
        let outcome = match read_current(&path) {
            Ok(bytes) => Ok(bytes),
            Err(FilesError::Disk { path: at, action, .. }) => {
                assert_eq!(at, path, "{name}");
                Err(action)
            }
            Err(other) => panic!("{name}: unexpected error: {other:?}"),
        };
        assert_eq!(outcome, expected, "{name}");
    }
}
