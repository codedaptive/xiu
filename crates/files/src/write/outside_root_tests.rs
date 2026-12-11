//! outside_root names the path relative to the root when absolute under it, else as given, and keeps the path field.

use super::outside_root::outside_root;
use crate::FilesError;
use std::path::Path;

#[test]
fn outside_root_reason() {
    let cases = [
        ("relative", "a/b", "outside the repository root: a/b"),
        ("absolute under root", "/r/a/b", "outside the repository root: a/b"),
        ("absolute elsewhere", "/elsewhere/x", "outside the repository root: /elsewhere/x"),
    ];
    for (name, given, expected) in cases {
        let error = outside_root(Path::new("/r"), Path::new(given));
        assert!(
            matches!(&error, FilesError::Refused { path, reason } if path == Path::new(given) && reason == expected),
            "{name}: {error:?}"
        );
    }
}
