// codechi:test zut
use super::FilesError;
use crate::write::outside_root::outside_root;
use std::path::Path;

#[test]
fn files_error_is_outside_root() {
    let cases = [
        ("outside root", outside_root(Path::new("/r"), Path::new("/r"), Path::new("a/b")), true),
        ("other refused", FilesError::refused(Path::new("a"), "outside the zone walls: a"), false),
        ("no colon", FilesError::refused(Path::new("a"), "outside the repository root"), false),
        ("prefix alone", FilesError::refused(Path::new("a"), "outside the repository root: "), true),
        ("no space", FilesError::refused(Path::new("a"), "outside the repository root:a"), false),
        ("embedded", FilesError::refused(Path::new("a"), "not outside the repository root: a"), false),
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
