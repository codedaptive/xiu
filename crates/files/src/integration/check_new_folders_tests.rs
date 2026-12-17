// codechi:test zit
use super::scratch_dir_tests::ScratchDir;
use crate::{check_new_folders, FilesError};
use std::fs;
use std::path::Path;

#[test]
fn check_new_folders_outcomes() {
    let rows = [
        ("folder above walls", "in/x/y", "in/x/y/a/new", false, Some("outside the zone walls: in/x")),
        ("folder inside walls", "in", "in/x/new", false, None),
        ("nothing missing", "in", "in/new", false, None),
        ("file among parents", "in/x/y", "in/x/y/new", true, None),
    ];
    for (name, walls, path, parent_is_file, refusal) in rows {
        let root = ScratchDir::new();
        fs::create_dir(root.path().join("in")).unwrap();
        if parent_is_file {
            fs::write(root.path().join("in/x"), b"existing file").unwrap();
        }
        let result = check_new_folders(root.path(), Some(walls), Path::new(path));
        match (result, refusal) {
            (Ok(()), None) => {}
            (Err(FilesError::Refused { path: actual_path, reason }), Some(expected)) => {
                assert_eq!(actual_path, Path::new(path), "{name}: refusal path");
                assert_eq!(reason, expected, "{name}: refusal reason");
            }
            (actual, expected) => panic!("{name}: expected {expected:?}, got {actual:?}"),
        }
        let root_entries: Vec<_> = fs::read_dir(root.path()).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        assert_eq!(root_entries, ["in"], "{name}: root changed");
        let in_entries: Vec<_> = fs::read_dir(root.path().join("in"))
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        if parent_is_file {
            assert_eq!(in_entries, ["x"], "{name}: in changed");
            assert_eq!(fs::read(root.path().join("in/x")).unwrap(), b"existing file", "{name}: file changed");
        } else {
            assert!(in_entries.is_empty(), "{name}: in changed: {in_entries:?}");
        }
        assert!(!root.path().join(path).exists(), "{name}: target was created");
    }
}
