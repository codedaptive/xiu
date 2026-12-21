// codechi:test zut
//! FilesError::exists builds Exists from a &str, a &Path or a PathBuf.

use super::FilesError;
use std::path::{Path, PathBuf};

#[test]
fn files_error_exists() {
    let cases = [
        ("str", FilesError::exists("/w/a.rs"), PathBuf::from("/w/a.rs"), "/w/a.rs already exists"),
        ("path", FilesError::exists(Path::new("b/c.rs")), PathBuf::from("b/c.rs"), "b/c.rs already exists"),
        ("pathbuf", FilesError::exists(PathBuf::from("d.rs")), PathBuf::from("d.rs"), "d.rs already exists"),
    ];
    for (name, error, expected, message) in cases {
        assert_eq!(error.to_string(), message, "{name}");
        assert!(matches!(error, FilesError::Exists { path, folder: false } if path == expected), "{name}");
    }
}
