// codechi:test zit
//! FilesError::is_outside_root is true only for the Refused outside_root builds.

use super::FilesError;
use crate::write::outside_root::outside_root;
use std::path::Path;

#[test]
fn files_error_is_outside_root() {
    let cases = [
        ("outside root", outside_root(Path::new("/r"), Path::new("/r"), Path::new("a/b")), true),
        ("other refused", FilesError::refused(Path::new("a"), "outside the zone walls: a"), false),
        ("no colon", FilesError::refused(Path::new("a"), "outside the repository root"), false),
        ("exists", FilesError::Exists { path: "a".into(), folder: false }, false),
        ("missing", FilesError::Missing { path: "a".into() }, false),
    ];
    for (name, error, expected) in cases {
        assert_eq!(error.is_outside_root(), expected, "{name}");
    }
}
