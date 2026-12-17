// codechi:test zit
//! outside_root names an absolute path relative to the root, else the canonical root, when under it, else as given,
//! and keeps the path field.

use super::outside_root::outside_root;
use crate::FilesError;
use std::path::Path;

#[test]
fn outside_root_reason() {
    let root = if cfg!(windows) { "C:\\r" } else { "/r" };
    let canonical = if cfg!(windows) { "C:\\c" } else { "/c" };
    let under_canonical = if cfg!(windows) { "C:\\c\\a\\b" } else { "/c/a/b" };
    let under = if cfg!(windows) { "C:\\r\\a\\b" } else { "/r/a/b" };
    let elsewhere = if cfg!(windows) { "C:\\elsewhere\\x" } else { "/elsewhere/x" };
    let elsewhere_reason = if cfg!(windows) {
        "outside the repository root: C:\\elsewhere\\x"
    } else {
        "outside the repository root: /elsewhere/x"
    };
    let cases = [
        ("relative", "a/b", "outside the repository root: a/b"),
        ("absolute under root", under, "outside the repository root: a/b"),
        ("absolute elsewhere", elsewhere, elsewhere_reason),
        ("absolute under canonical root", under_canonical, "outside the repository root: a/b"),
    ];
    for (name, given, expected) in cases {
        let error = outside_root(Path::new(root), Path::new(canonical), Path::new(given));
        assert!(
            matches!(&error, FilesError::Refused { path, reason } if path == Path::new(given) && reason == expected),
            "{name}: {error:?}"
        );
    }
}
