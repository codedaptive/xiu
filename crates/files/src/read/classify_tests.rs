// codechi:test zut
use super::classify;
use crate::FilesError;
use std::io::{self, ErrorKind};
use std::path::Path;

#[test]
fn classify_outcomes() {
    let path = Path::new("/w/a.rs");
    let denied = io::Error::from(ErrorKind::PermissionDenied);
    let FilesError::Disk { path: at, action, source } = classify(path, Err(denied)).unwrap_err() else {
        panic!("expected a disk error");
    };
    assert_eq!(at, Path::new("/w/a.rs"));
    assert_eq!(action, "read");
    assert_eq!(source.kind(), ErrorKind::PermissionDenied);
}
