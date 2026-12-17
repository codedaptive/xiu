// codechi:test zit
//! create_link reports whether an existing destination is a folder.

use super::scratch_dir_tests::ScratchDir;
use crate::write::create_link::create_link;
use crate::FilesError;
use std::fs;
use std::path::Path;

#[test]
fn create_link_existing_destination() {
    for (name, folder) in [("file", false), ("folder", true)] {
        let dir = ScratchDir::new();
        let target = dir.path().join("target");
        if folder {
            fs::create_dir(&target).unwrap();
        } else {
            fs::write(&target, b"existing").unwrap();
        }
        let result = create_link(&target, Path::new("link-text"));
        assert!(matches!(&result, Err(FilesError::Exists { path, folder: actual }) if path == &target && *actual == folder), "{name}: {result:?}");
    }
}
