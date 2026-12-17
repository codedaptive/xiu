// codechi:test zit
//! write_atomic onto a folder: a Disk error with action "rename onto", the folder and its child kept, no temp left.

use super::scratch_dir_tests::ScratchDir;
use crate::write::write_atomic::write_atomic;
use crate::FilesError;
use std::fs;

#[test]
fn write_atomic_onto_a_folder() {
    let dir = ScratchDir::new();
    let target = dir.path().join("target");
    fs::create_dir(&target).unwrap();
    fs::write(target.join("child"), b"child bytes\n").unwrap();
    match write_atomic(&target, b"new bytes\n") {
        Err(FilesError::Disk { path, action, .. }) => {
            assert_eq!(path, target);
            assert_eq!(action, "rename onto");
        }
        other => panic!("expected a disk error, got {other:?}"),
    }
    assert!(target.is_dir());
    assert_eq!(fs::read(target.join("child")).unwrap(), b"child bytes\n");
    let inside: Vec<_> = fs::read_dir(&target).unwrap().map(|entry| entry.unwrap().file_name()).collect();
    assert_eq!(inside, ["child"]);
    let left: Vec<_> = fs::read_dir(dir.path()).unwrap().map(|entry| entry.unwrap().file_name()).collect();
    assert!(left.iter().all(|entry| !entry.to_string_lossy().contains(".xiu-tmp-")), "{left:?}");
}
