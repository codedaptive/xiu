//! FilesError's source: the io error for Disk, none for the others.

use super::FilesError;
use std::error::Error;
use std::io;
use std::path::PathBuf;

#[test]
fn files_error_source() {
    let path = PathBuf::from("/w/a.rs");
    let cases = [
        (
            "disk",
            FilesError::Disk { path: path.clone(), action: "read", source: io::Error::other("boom") },
            Some("boom"),
        ),
        ("exists", FilesError::Exists { path: path.clone() }, None),
        ("missing", FilesError::Missing { path }, None),
    ];
    for (name, error, expected) in cases {
        assert_eq!(error.source().map(ToString::to_string).as_deref(), expected, "{name}");
    }
}
