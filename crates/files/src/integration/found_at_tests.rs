// codechi:test zit
//! found_at reports what is at a location without following the final symlink.

use super::scratch_dir_tests::ScratchDir;
use crate::write::found_at::found_at;
use std::fs;

#[test]
fn found_at_outcomes() {
    for (name, expected) in [("nothing", None), ("file", Some(false)), ("folder", Some(true))] {
        let dir = ScratchDir::new();
        let location = dir.path().join("target");
        match name {
            "file" => fs::write(&location, b"file").unwrap(),
            "folder" => fs::create_dir(&location).unwrap(),
            _ => {}
        }
        assert_eq!(found_at(&location).unwrap(), expected, "{name}");
    }
}

#[cfg(unix)]
#[test]
fn found_at_does_not_follow_links() {
    use std::os::unix::fs::symlink;

    for (name, target) in [("folder link", "folder"), ("dangling link", "missing")] {
        let dir = ScratchDir::new();
        fs::create_dir(dir.path().join("folder")).unwrap();
        let location = dir.path().join("link");
        symlink(target, &location).unwrap();
        assert_eq!(found_at(&location).unwrap(), Some(false), "{name}");
    }
}
