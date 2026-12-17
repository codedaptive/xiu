// codechi:test zit
//! delete_file on a folder: a Disk error with action "delete", the folder and its child kept.

use super::scratch_dir_tests::ScratchDir;
use crate::FilesError;
use std::fs;

#[test]
fn delete_file_on_a_folder() {
    let dir = ScratchDir::new();
    let path = dir.path().join("folder");
    fs::create_dir(&path).unwrap();
    fs::write(path.join("child"), b"child bytes\n").unwrap();
    match crate::delete_file(&path) {
        Err(FilesError::Disk { path: at, action, .. }) => {
            assert_eq!(at, path);
            assert_eq!(action, "delete");
        }
        other => panic!("expected a disk error, got {other:?}"),
    }
    assert!(path.is_dir());
    assert_eq!(fs::read(path.join("child")).unwrap(), b"child bytes\n");
    let inside: Vec<_> = fs::read_dir(&path).unwrap().map(|entry| entry.unwrap().file_name()).collect();
    assert_eq!(inside, ["child"]);
}
