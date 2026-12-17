// codechi:test zut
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
        ("exists", FilesError::Exists { path: PathBuf::from("/w/a.rs"), folder: false }, "/w/a.rs already exists"),
        (
            "exists folder",
            FilesError::Exists { path: PathBuf::from("/w/a"), folder: true },
            "/w/a already exists as a folder",
        ),
        ("missing", FilesError::Missing { path: PathBuf::from("/w/a.rs") }, "/w/a.rs does not exist"),
        (
            "stale, both hashes",
            FilesError::Stale {
                path: PathBuf::from("a.rs"),
                expected: Some("aa11".to_string()),
                found: Some("bb22".to_string()),
            },
            "a.rs has changed: expected aa11, found bb22",
        ),
        (
            "stale, expected absent",
            FilesError::Stale { path: PathBuf::from("a.rs"), expected: None, found: Some("bb22".to_string()) },
            "a.rs has changed: expected absent, found bb22",
        ),
        (
            "stale, found absent",
            FilesError::Stale { path: PathBuf::from("a.rs"), expected: Some("aa11".to_string()), found: None },
            "a.rs has changed: expected aa11, found absent",
        ),
        (
            "refused",
            FilesError::Refused { path: PathBuf::from(".xiu/batches/x.json"), reason: "no batch record".to_string() },
            ".xiu/batches/x.json: no batch record",
        ),
    ];
    for (name, error, expected) in cases {
        assert_eq!(error.to_string(), expected, "{name}");
    }
}
