use super::named_as;
use files::FilesError::{Disk, Exists, Missing, Refused, Stale};
use std::io;
use std::path::Path;

#[test]
fn named_as_changes_only_the_target_inside_the_repository() {
    let target = Path::new("/repo/a/gone/x.txt");
    for (error, expected) in [
        (
            Refused { path: target.into(), reason: "is under a dangling symlink: a/gone".into() },
            "a/gone/x.txt: is under a dangling symlink: a/gone",
        ),
        (Exists { path: target.into(), folder: false }, "a/gone/x.txt already exists"),
        (
            Disk { path: target.into(), action: "read", source: io::Error::other("unavailable") },
            "could not read a/gone/x.txt: unavailable",
        ),
        (
            Stale { path: target.into(), expected: Some("abc".into()), found: None },
            "a/gone/x.txt has changed: expected abc, found absent",
        ),
        (Missing { path: "/repo/other.txt".into() }, "/repo/other.txt does not exist"),
        (
            Refused { path: target.into(), reason: "outside the repository root: /repo/a/gone/x.txt".into() },
            "/repo/a/gone/x.txt: outside the repository root: /repo/a/gone/x.txt",
        ),
    ] {
        assert_eq!(named_as(error, target, "a/gone/x.txt").to_string(), expected);
    }
}
