// codechi:test zit
#![cfg(unix)]

use super::scratch_dir_tests::ScratchDir;
use crate::{check_target, resolve_path, FilesError, TargetOp};
use std::fs;
use std::os::unix::fs::symlink;
use std::path::Path;

#[test]
fn resolve_path_outcomes() {
    let rows = [
        ("link location", "in/link", false, Some("in/link")),
        ("link target", "in/link", true, Some("in/target")),
        ("dangling parent, no follow", "in/gone/new", false, None),
        ("dangling parent, follow", "in/gone/new", true, None),
    ];
    for (name, path, follow, expected) in rows {
        let scratch = ScratchDir::new();
        let root = scratch.path();
        fs::create_dir(root.join("in")).unwrap();
        fs::write(root.join("in/target"), b"target").unwrap();
        symlink(root.join("in/target"), root.join("in/link")).unwrap();
        symlink(root.join("in/nowhere"), root.join("in/gone")).unwrap();
        let path = Path::new(path);
        let result = resolve_path(root, None, path, follow);
        if let Some(expected) = expected {
            assert_eq!(result.unwrap(), fs::canonicalize(root).unwrap().join(expected), "{name}");
        } else {
            let Err(FilesError::Refused { path: checked_path, reason: checked_reason }) =
                check_target(root, None, path, TargetOp::Delete)
            else {
                panic!("{name}: check_target did not refuse the path");
            };
            assert!(checked_reason.starts_with("is under a dangling symlink"), "{name}: {checked_reason}");
            let Err(FilesError::Refused { path: resolved_path, reason: resolved_reason }) = result else {
                panic!("{name}: resolve_path did not refuse the path");
            };
            assert_eq!((resolved_path, resolved_reason), (checked_path, checked_reason), "{name}");
        }
    }
}

#[test]
fn resolve_path_canonical_spelling_under_alias_root() {
    let scratch = ScratchDir::new();
    let real = fs::canonicalize(scratch.path()).unwrap();
    let alias = scratch.path().join("alias");
    symlink(&real, &alias).unwrap();
    fs::create_dir(real.join("in")).unwrap();
    symlink(real.join("in/nowhere"), real.join("in/gone")).unwrap();
    let path = real.join("in/gone/new");

    let Err(FilesError::Refused { path: resolved_path, reason: resolved_reason }) =
        resolve_path(&alias, None, &path, false) else { panic!("resolve_path did not refuse the path") };
    let Err(FilesError::Refused { path: checked_path, reason: checked_reason }) =
        check_target(&alias, None, &path, TargetOp::Delete) else { panic!("check_target did not refuse the path") };
    assert_eq!(
        (resolved_path, resolved_reason.as_str(), checked_path, checked_reason.as_str()),
        (path.clone(), "is under a dangling symlink: in/gone", path, "is under a dangling symlink: in/gone"),
    );
}

#[test]
fn resolve_path_climbs_out_of_root() {
    let scratch = ScratchDir::new();
    let root = scratch.path().join("root");
    fs::create_dir_all(root.join("in")).unwrap();
    symlink(root.join("in/nowhere"), scratch.path().join("gone")).unwrap();
    let outside = scratch.path().join("gone/x");
    let rows = [
        ("leaves the root early", Path::new("../nope/../gone/x").to_path_buf(), "outside the repository root: ../nope/../gone/x".to_string()),
        ("absolute path under neither root spelling, dangling link outside", outside.clone(), format!("outside the repository root: {}", outside.display())),
    ];
    for (row, path, expected) in rows {
        for (name, error) in [
            ("resolve_path", resolve_path(&root, None, &path, false).unwrap_err()),
            ("check_target", check_target(&root, None, &path, TargetOp::Write).unwrap_err()),
        ] {
            assert!(error.is_outside_root(), "{row}: {name}: not outside root: {error:?}");
            let FilesError::Refused { path: actual, reason } = error else {
                panic!("{row}: {name}: did not refuse the path");
            };
            assert_eq!(actual, path, "{row}: {name}: refusal path");
            assert_eq!(reason, expected, "{row}: {name}: refusal reason");
        }
    }
}
