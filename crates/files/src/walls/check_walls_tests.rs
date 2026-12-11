//! check_walls: no walls allow all; whole-component cover; "." the whole repo; climbing out, absolute and drive
//! walls refused; the first outside path in input order refused with its reason; '\' a separator only on Windows.

use super::check_walls;
use crate::FilesError;
use std::path::PathBuf;

/// A row: its label, the walls, the paths, and `Ok` or the refused path with its reason.
type Case = (&'static str, Option<&'static str>, &'static [&'static str], Result<(), (&'static str, &'static str)>);

#[test]
fn check_walls_cases() {
    let backslash = if cfg!(windows) {
        Ok(())
    } else {
        Err(("crates\\files\\a.rs", "outside the zone walls: crates\\files\\a.rs"))
    };
    let cases: [Case; 18] = [
        ("unset", None, &["/etc/passwd", "../x"], Ok(())),
        ("empty", Some(""), &["/etc/passwd"], Ok(())),
        ("only colons", Some(":::"), &["../x"], Ok(())),
        ("subpaths", Some("crates/files"), &["crates/files", "crates/files/src/lib.rs"], Ok(())),
        (
            "whole components",
            Some("crates/ref"),
            &["crates/refactor/x.rs"],
            Err(("crates/refactor/x.rs", "outside the zone walls: crates/refactor/x.rs")),
        ),
        ("dot wall", Some("."), &["Cargo.toml", "crates/edits/src/lib.rs"], Ok(())),
        ("dot slash wall", Some("./"), &["Cargo.toml"], Ok(())),
        ("empty segment ignored", Some("crates/files::"), &["crates/files/a.rs"], Ok(())),
        ("dot dot inside", Some("crates/files"), &["crates/files/src/../a.rs"], Ok(())),
        ("climbs out", Some("."), &["../x"], Err(("../x", "outside the zone walls: ../x"))),
        (
            "climbs out of the wall",
            Some("crates/files"),
            &["crates/files/../../x"],
            Err(("crates/files/../../x", "outside the zone walls: crates/files/../../x")),
        ),
        ("absolute", Some("."), &["/etc/passwd"], Err(("/etc/passwd", "outside the zone walls: /etc/passwd"))),
        ("leading backslash", Some("."), &["\\x"], Err(("\\x", "outside the zone walls: \\x"))),
        ("drive path", Some("."), &["C:x"], Err(("C:x", "outside the zone walls: C:x"))),
        ("two walls", Some("a:b"), &["a/x", "b/y"], Ok(())),
        ("drive wall covers nothing", Some("a:/b"), &["a/x"], Err(("a/x", "outside the zone walls: a/x"))),
        (
            "first outside in input order",
            Some("crates/files"),
            &["crates/files/a.rs", "docs/x.md", "README.md"],
            Err(("docs/x.md", "outside the zone walls: docs/x.md")),
        ),
        ("backslash separator", Some("crates/files"), &["crates\\files\\a.rs"], backslash),
    ];
    for (label, walls, paths, expected) in cases {
        let outcome = check_walls(walls, paths).map_err(|error| match error {
            FilesError::Refused { path, reason } => (path, reason),
            other => panic!("{label}: {other:?}"),
        });
        let expected = expected.map_err(|(path, reason)| (PathBuf::from(path), reason.to_string()));
        assert_eq!(outcome, expected, "{label}");
    }
}
