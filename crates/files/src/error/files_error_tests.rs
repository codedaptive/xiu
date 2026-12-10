//! FilesError's message for each variant.

use super::FilesError;
use std::io;
use std::path::PathBuf;

#[test]
fn files_error_display() {
    let cases = [
        (
            "disk",
            FilesError::Disk {
                path: PathBuf::from("/w/a.rs"),
                action: "rename onto",
                source: io::Error::other("boom"),
            },
            "could not rename onto /w/a.rs: boom",
        ),
        ("exists", FilesError::Exists { path: PathBuf::from("/w/a.rs") }, "/w/a.rs already exists"),
        ("missing", FilesError::Missing { path: PathBuf::from("/w/a.rs") }, "/w/a.rs does not exist"),
    ];
    for (name, error, expected) in cases {
        assert_eq!(error.to_string(), expected, "{name}");
    }
}
