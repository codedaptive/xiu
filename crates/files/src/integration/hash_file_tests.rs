// codechi:test zit
//! hash_file on files with known hashes, a missing path and a path that cannot be read as a file.

use super::scratch_dir_tests::ScratchDir;
use crate::hash_file;
use crate::FilesError;
use std::fs;

#[test]
fn hash_file_outcomes() {
    let dir = ScratchDir::new();
    fs::write(dir.path().join("empty"), b"").unwrap();
    fs::write(dir.path().join("abc"), b"abc").unwrap();
    fs::create_dir(dir.path().join("folder")).unwrap();
    let cases = [
        ("empty", "empty", "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"),
        ("abc", "abc", "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"),
        ("missing", "absent", "missing"),
        ("folder", "folder", "disk read"),
    ];
    for (name, file, expected) in cases {
        let path = dir.path().join(file);
        let outcome = match hash_file(&path) {
            Ok(hash) => hash,
            Err(FilesError::Missing { path: at }) if at == path => "missing".to_string(),
            Err(FilesError::Disk { path: at, action, .. }) if at == path => format!("disk {action}"),
            Err(other) => format!("{other:?}"),
        };
        assert_eq!(outcome, expected, "{name}");
    }
}
