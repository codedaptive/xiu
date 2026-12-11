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
fn resolve_path_outside_root_first() {
    let rows = [
        ("outward link then dangling beyond", "in/away/gone/x.txt", "outside the repository root: in/away/gone/x.txt"),
        ("dangling link text leads out", "in/gone/new", "outside the repository root: in/gone/new"),
    ];
    let mut actual = Vec::new();
    let mut expected = Vec::new();
    for (name, path, reason) in rows {
        let scratch = ScratchDir::new();
        let outside = ScratchDir::new();
        let root = scratch.path();
        fs::create_dir(root.join("in")).unwrap();
        match name {
            "outward link then dangling beyond" => {
                symlink(outside.path(), root.join("in/away")).unwrap();
                symlink(outside.path().join("nowhere"), outside.path().join("gone")).unwrap();
            }
            _ => symlink(outside.path().join("nowhere"), root.join("in/gone")).unwrap(),
        }
        let path = Path::new(path);
        let error = resolve_path(root, None, path, false).unwrap_err();
        let outside_root = error.is_outside_root();
        let FilesError::Refused { path: resolved_path, reason: resolved_reason } = error else {
            panic!("{name}: resolve_path did not refuse the path");
        };
        let Err(FilesError::Refused { path: checked_path, reason: checked_reason }) =
            check_target(root, None, path, TargetOp::Write) else { panic!("{name}: check_target did not refuse the path") };
        actual.push((name, outside_root, resolved_path, resolved_reason, checked_path, checked_reason));
        expected.push((name, true, path.to_path_buf(), reason.to_owned(), path.to_path_buf(), reason.to_owned()));
    }
    assert_eq!(actual, expected);
}
