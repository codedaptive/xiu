// codechi:test zut
//! check_batch_path: absolute, `..` anywhere and no file name refused with their reasons; `.` components accepted.

use super::check_batch_path;
use crate::FilesError;
use std::path::{Path, PathBuf};

#[test]
fn check_batch_path_cases() {
    const ABSOLUTE: &str = "is absolute; a batch path is relative to the repository root";
    const PARENT: &str = "has a .. component; a batch path stays inside the repository";
    const NO_FILE: &str = "names no file; a batch path names a file inside the repository";
    let cases = [
        ("/etc/passwd", Err(("/etc/passwd", ABSOLUTE))),
        ("../x", Err(("../x", PARENT))),
        ("a/../b", Err(("a/../b", PARENT))),
        ("a/..", Err(("a/..", PARENT))),
        ("", Err(("", NO_FILE))),
        (".", Err((".", NO_FILE))),
        ("./a.txt", Ok(())),
        ("sub/./a.txt", Ok(())),
        ("src/lib.rs", Ok(())),
    ];
    for (path, expected) in cases {
        let outcome = check_batch_path(Path::new(path)).map_err(|error| match error {
            FilesError::Refused { path, reason } => (path, reason),
            other => panic!("{path:?}: {other:?}"),
        });
        let expected = expected.map_err(|(path, reason)| (PathBuf::from(path), reason.to_string()));
        assert_eq!(outcome, expected, "{path:?}");
    }
}
