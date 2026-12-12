use super::scratch_dir_tests::ScratchDir;
use crate::{read_current_at, FilesError};
use std::fs;
use std::path::Path;

#[test]
fn read_current_at_outcomes() {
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
        let outcome = read_current_at(dir.path(), Path::new(file)).map_err(|error| match error {
            FilesError::Disk { path, action, .. } => {
                assert_eq!(path, Path::new("folder"), "{name}");
                action
            }
            other => panic!("{name}: unexpected error: {other:?}"),
        });
        assert_eq!(outcome, expected, "{name}");
    }
}
