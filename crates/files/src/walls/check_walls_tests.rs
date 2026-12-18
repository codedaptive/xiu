// codechi:test zut
//! check_walls: no walls allow all; whole-component cover; "." the whole repo; climbing out and absolute paths
//! refused; absolute and drive walls cover nothing; the first outside path in input order refused with its
//! reason; '\' a separator only on Windows.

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
    let backslash_name = if cfg!(windows) {
        Ok(())
    } else {
        Err(("crates/refactor\\x.rs", "outside the zone walls: crates/refactor\\x.rs"))
    };
    let backslash_wall = if cfg!(windows) {
        Ok(())
    } else {
        Err(("crates/refactor/x.rs", "outside the zone walls: crates/refactor/x.rs"))
    };
    let cases: [Case; 30] = [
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
        (
            "dot dot leaves the wall",
            Some("crates/refactor"),
            &["crates/refactor/../files/x.rs"],
            Err(("crates/refactor/../files/x.rs", "outside the zone walls: crates/refactor/../files/x.rs")),
        ),
        (
            "absolute wall covers nothing",
            Some("/crates"),
            &["crates/x.rs"],
            Err(("crates/x.rs", "outside the zone walls: crates/x.rs")),
        ),
        ("backslash drive path", Some("."), &["C:\\x"], Err(("C:\\x", "outside the zone walls: C:\\x"))),
        ("lowercase drive slash path", Some("."), &["c:/x"], Err(("c:/x", "outside the zone walls: c:/x"))),
        ("unc path", Some("."), &["\\\\server\\x"], Err(("\\\\server\\x", "outside the zone walls: \\\\server\\x"))),
        (
            "backslash drive wall covers nothing",
            Some("C:\\crates"),
            &["C/x.rs"],
            Err(("C/x.rs", "outside the zone walls: C/x.rs")),
        ),
        (
            "drive wall beside a real wall",
            Some("crates/refactor:C:\\x"),
            &["crates/refactor/a.rs", "C/x.rs"],
            Err(("C/x.rs", "outside the zone walls: C/x.rs")),
        ),
        ("backslash in a name", Some("crates/refactor"), &["crates/refactor\\x.rs"], backslash_name),
        ("backslash wall", Some("crates\\refactor"), &["crates/refactor/x.rs"], backslash_wall),
        ("dot and repeated slashes", Some("./crates//refactor/"), &["./crates/refactor//./x.rs"], Ok(())),
        ("no paths", Some("crates/refactor"), &[], Ok(())),
        (
            "empty segments, outside",
            Some("::crates/refactor:"),
            &["x.rs"],
            Err(("x.rs", "outside the zone walls: x.rs")),
        ),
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
