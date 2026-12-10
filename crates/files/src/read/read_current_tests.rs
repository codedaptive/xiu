//! classify on a read's bytes, a missing file and any other read failure.

use super::classify;
use crate::FilesError;
use std::io::{self, ErrorKind};
use std::path::Path;

#[test]
fn classify_outcomes() {
    let path = Path::new("/w/a.rs");
    let cases = [
        ("bytes", Ok(b"abc".to_vec()), Ok(Some(b"abc".to_vec()))),
        ("missing", Err(io::Error::from(ErrorKind::NotFound)), Ok(None)),
        ("denied", Err(io::Error::from(ErrorKind::PermissionDenied)), Err("read")),
    ];
    for (name, read, expected) in cases {
        let outcome = match classify(path, read) {
            Ok(bytes) => Ok(bytes),
            Err(FilesError::Disk { path: at, action, .. }) => {
                assert_eq!(at, Path::new("/w/a.rs"), "{name}");
                Err(action)
            }
            Err(other) => panic!("{name}: unexpected error: {other:?}"),
        };
        assert_eq!(outcome, expected, "{name}");
    }
}
