// codechi:test zit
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
        ("exists", FilesError::Exists { path: path.clone(), folder: false }, None),
        ("missing", FilesError::Missing { path: path.clone() }, None),
        ("stale", FilesError::Stale { path: path.clone(), expected: Some("aa".to_string()), found: None }, None),
        ("refused", FilesError::Refused { path, reason: "no batch record".to_string() }, None),
    ];
    for (name, error, expected) in cases {
        assert_eq!(error.source().map(ToString::to_string).as_deref(), expected, "{name}");
    }
}
