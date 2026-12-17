// codechi:test zit
//! FilesError::exists_folder builds Exists with the folder flag from a &str, a &Path or a PathBuf.

use super::FilesError;
use std::path::{Path, PathBuf};

#[test]
fn files_error_exists_folder() {
    let cases = [
        ("str", FilesError::exists_folder("/w/a.rs"), PathBuf::from("/w/a.rs"), "/w/a.rs already exists as a folder"),
        ("path", FilesError::exists_folder(Path::new("b/c")), PathBuf::from("b/c"), "b/c already exists as a folder"),
        ("pathbuf", FilesError::exists_folder(PathBuf::from("d")), PathBuf::from("d"), "d already exists as a folder"),
    ];
    for (name, error, expected, message) in cases {
        assert_eq!(error.to_string(), message, "{name}");
        assert!(matches!(error, FilesError::Exists { path, folder: true } if path == expected), "{name}");
    }
}
