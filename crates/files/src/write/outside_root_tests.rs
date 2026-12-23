// codechi:test zut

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
    let rooted_driveless: &[(&str, &str, &str)] = if cfg!(windows) {
        &[
            ("rooted driveless under root", "\\r\\x", "outside the repository root: x"),
            ("rooted driveless elsewhere", "\\other\\x", "outside the repository root: C:\\other\\x"),
        ]
    } else {
        &[]
    };
    let cases = [
        ("relative", "a/b", "outside the repository root: a/b"),
        ("absolute under root", under, "outside the repository root: a/b"),
        ("absolute elsewhere", elsewhere, elsewhere_reason),
        ("absolute under canonical root", under_canonical, "outside the repository root: a/b"),
    ];
    for &(name, given, expected) in cases.iter().chain(rooted_driveless) {
        let error = outside_root(Path::new(root), Path::new(canonical), Path::new(given));
        assert!(
            matches!(&error, FilesError::Refused { path, reason, why: crate::RefusedWhy::OutsideRoot } if path == Path::new(given) && reason == expected),
            "{name}: {error:?}"
        );
    }
}
