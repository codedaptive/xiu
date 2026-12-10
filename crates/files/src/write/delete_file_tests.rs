//! delete_file: an existing file is removed; a missing path and a folder say why not.

use super::delete_file::delete_file;
use crate::scratch_dir_tests::ScratchDir;
use crate::FilesError;
use std::fs;

#[test]
fn delete_file_outcomes() {
    let dir = ScratchDir::new();
    fs::write(dir.path().join("file"), b"bytes\n").unwrap();
    fs::create_dir(dir.path().join("folder")).unwrap();
    let cases = [("existing file", "file", "deleted"), ("missing", "absent", "missing"), ("folder", "folder", "disk delete")];
    for (name, file, expected) in cases {
        let path = dir.path().join(file);
        let outcome = match delete_file(&path) {
            Ok(()) => "deleted".to_string(),
            Err(FilesError::Missing { path: at }) if at == path => "missing".to_string(),
            Err(FilesError::Disk { path: at, action, .. }) if at == path => format!("disk {action}"),
            Err(other) => format!("{other:?}"),
        };
        assert_eq!(outcome, expected, "{name}");
    }
    assert!(!dir.path().join("file").exists());
    assert!(dir.path().join("folder").is_dir());
}
