// codechi:test zut
use crate::{FilesError, RefusedWhy};
use std::path::Path;

#[test]
fn files_error_is_outside_root() {
    let path = Path::new("a");
    let cases = [
        ("outside root", FilesError::refused_as(path, "blocked", RefusedWhy::OutsideRoot), true),
        ("other with root text", FilesError::refused_as(path, "outside the repository root: a", RefusedWhy::Other), false),
        ("outside walls", FilesError::refused_as(path, "outside the zone walls: a", RefusedWhy::OutsideWalls), false),
        (
            "disk",
            FilesError::Disk { path: "a".into(), action: "read", source: std::io::Error::other("boom") },
            false,
        ),
        ("stale", FilesError::Stale { path: "a".into(), expected: Some("aa".into()), found: None }, false),
        ("exists", FilesError::Exists { path: "a".into(), folder: false }, false),
        ("missing", FilesError::Missing { path: "a".into() }, false),
    ];
    for (name, error, expected) in cases {
        assert_eq!(error.is_outside_root(), expected, "{name}");
    }
}
