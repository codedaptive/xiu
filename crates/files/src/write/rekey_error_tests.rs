// codechi:test zut
use super::rekey_error::rekey_error;
use crate::FilesError::*;
use crate::RefusedWhy;
use std::io::Error;
use std::path::Path;

#[test]
fn rekey_error_changes_only_non_stale_paths() {
    let cases = [
        ("disk", Disk { path: "a/old".into(), action: "read", source: Error::other("broken") }),
        ("exists", Exists { path: "a/old".into(), folder: true }),
        ("missing", Missing { path: "a/old".into() }),
        ("refused", Refused { path: "a/old".into(), reason: "blocked".into(), why: RefusedWhy::Link }),
        ("stale", Stale { path: "a/old".into(), expected: Some("one".into()), found: Some("two".into()) }),
    ];
    for (case, error) in cases {
        match (case, rekey_error(Path::new("b/new"), error)) {
            ("disk", Disk { path, action, source }) => {
                assert_eq!(path, Path::new("b/new"));
                assert_eq!(action, "read");
                assert_eq!(source.to_string(), "broken");
            }
            ("exists", Exists { path, folder }) => {
                assert_eq!(path, Path::new("b/new"));
                assert!(folder);
            }
            ("missing", Missing { path }) => assert_eq!(path, Path::new("b/new")),
            ("refused", Refused { path, reason, why }) => {
                assert_eq!(path, Path::new("b/new"));
                assert_eq!(reason, "blocked");
                assert_eq!(why, RefusedWhy::Link);
            }
            ("stale", Stale { path, expected, found }) => {
                assert_eq!(path, Path::new("a/old"));
                assert_eq!(expected.as_deref(), Some("one"));
                assert_eq!(found.as_deref(), Some("two"));
            }
            (_, other) => panic!("{case}: {other:?}"),
        }
    }
}
