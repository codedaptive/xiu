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
