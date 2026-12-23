// codechi:test zit

use super::scratch_dir::ScratchDir;
#[cfg(unix)]
use crate::{check_new_folders, check_target, TargetOp};
use crate::{resolve_path, FilesError};
use std::fs;
#[cfg(unix)]
use std::os::unix::fs::symlink;
use std::path::Path;

#[cfg(unix)]
#[test]
fn resolve_destination_boundaries() {
    let dir = ScratchDir::new();
    let outside = ScratchDir::new();
    let root = fs::canonicalize(dir.path()).unwrap();
    fs::create_dir(root.join("in")).unwrap();
    fs::write(root.join("in/file"), b"old").unwrap();
    symlink("missing", root.join("in/gone")).unwrap();
    symlink("loop", root.join("in/loop")).unwrap();
    symlink(outside.path(), root.join("in/away")).unwrap();
    symlink(outside.path().join("missing"), root.join("in/broken")).unwrap();
    symlink("..", root.join("in/back")).unwrap();
    fs::write(root.join("other"), b"off limits").unwrap();
    symlink("../other", root.join("in/across")).unwrap();
    for (name, given, expected) in [
        ("folder", "in", Ok("in")),
        ("file parent", "in/file/new", Ok("in/file/new")),
        ("folder alias", "in/back/in/new", Ok("in/new")),
        ("final outward link", "in/away", Ok("in/away")),
        ("final dangling link", "in/gone", Ok("in/gone")),
        ("outside walls", "other", Err("outside the zone walls: other")),
        ("outward parent first", "in/away/x", Err("outside the repository root: in/away/x")),
        ("dangling parent spelling", "in/./gone/x", Err("is under a dangling symlink: in/gone")),
        ("file then climb", "in/file/../x", Err("climbs out of its folder with \"..\"")),
    ] {
        let path = Path::new(given);
        let location = resolve_path(&root, Some("in"), path, false);
        let folders = check_new_folders(&root, Some("in"), path);
        match expected {
            Ok(relative) => {
                assert_eq!(location.unwrap(), root.join(relative), "{name}");
                assert!(folders.is_ok(), "{name}: {folders:?}");
            }
            Err(reason) => {
                for answer in [location.map(drop), folders] {
                    assert!(matches!(answer, Err(FilesError::Refused { path: at, reason: why, .. })
                        if at == path && why == reason), "{name}");
                }
            }
        }
    }
    for (given, expected) in [
        ("in/gone", "is a dangling symlink"),
        ("in/loop", "is a dangling symlink"),
        ("in/away", "outside the repository root: in/away"),
        ("in/broken", "outside the repository root: in/broken"),
        ("in/across", "outside the zone walls: other"),
    ] {
        let answer = resolve_path(&root, Some("in"), Path::new(given), true);
        assert!(matches!(answer, Err(FilesError::Refused { path, reason, .. })
            if path == Path::new(given) && reason == expected), "{given}");
    }
    let path = root.join("in/missing/deep/new");
    assert_eq!(resolve_path(&root, Some("in/missing/deep"), &path, false).unwrap(), path);
    assert!(!root.join("in/missing").exists());
    assert!(!root.join("in/new").exists());
    assert_eq!(fs::read(root.join("in/file")).unwrap(), b"old");
    assert!(fs::read_dir(outside.path()).unwrap().next().is_none());
}

#[cfg(unix)]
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
            let Err(FilesError::Refused { path: checked_path, reason: checked_reason, .. }) =
                check_target(root, None, path, TargetOp::Delete)
            else {
                panic!("{name}: check_target did not refuse the path");
            };
            assert!(checked_reason.starts_with("is under a dangling symlink"), "{name}: {checked_reason}");
            let Err(FilesError::Refused { path: resolved_path, reason: resolved_reason, .. }) = result else {
                panic!("{name}: resolve_path did not refuse the path");
            };
            assert_eq!((resolved_path, resolved_reason), (checked_path, checked_reason), "{name}");
        }
    }
}

#[cfg(unix)]
#[test]
fn resolve_path_canonical_spelling_under_alias_root() {
    let scratch = ScratchDir::new();
    let real = fs::canonicalize(scratch.path()).unwrap();
    let alias = scratch.path().join("alias");
    symlink(&real, &alias).unwrap();
    fs::create_dir(real.join("in")).unwrap();
    symlink(real.join("in/nowhere"), real.join("in/gone")).unwrap();
    let path = real.join("in/gone/new");

    let Err(FilesError::Refused { path: resolved_path, reason: resolved_reason, .. }) =
        resolve_path(&alias, None, &path, false) else { panic!("resolve_path did not refuse the path") };
    let Err(FilesError::Refused { path: checked_path, reason: checked_reason, .. }) =
        check_target(&alias, None, &path, TargetOp::Delete) else { panic!("check_target did not refuse the path") };
    assert_eq!(
        (resolved_path, resolved_reason.as_str(), checked_path, checked_reason.as_str()),
        (path.clone(), "is under a dangling symlink: in/gone", path, "is under a dangling symlink: in/gone"),
    );
}

#[cfg(unix)]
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
            let FilesError::Refused { path: actual, reason, .. } = error else {
                panic!("{row}: {name}: did not refuse the path");
            };
            assert_eq!(actual, path, "{row}: {name}: refusal path");
            assert_eq!(reason, expected, "{row}: {name}: refusal reason");
        }
    }
}

#[cfg(windows)]
#[test]
fn resolve_path_rooted_driveless() {
    use std::path::{Component, PathBuf};
    let scratch = ScratchDir::new();
    let root = scratch.path();
    fs::create_dir(root.join("in")).unwrap();
    let drive: PathBuf = root.components().take_while(|part| matches!(part, Component::Prefix(_))).collect();
    let driveless: PathBuf = root.components().skip_while(|part| matches!(part, Component::Prefix(_))).collect();
    let inside = driveless.join("in").join("x");
    assert_eq!(
        resolve_path(root, Some("in"), &inside, false).unwrap(),
        fs::canonicalize(root).unwrap().join("in").join("x"),
        "inside the root and the walls"
    );
    let off_walls = driveless.join("other");
    let outside = Path::new("\\xiu-rooted-elsewhere\\x");
    for (name, given, expected) in [
        ("inside the root, outside the walls", off_walls.as_path(), "outside the zone walls: other".to_string()),
        ("outside the root", outside, format!("outside the repository root: {}", drive.join(outside).display())),
    ] {
        let answer = resolve_path(root, Some("in"), given, false);
        assert!(
            matches!(&answer, Err(FilesError::Refused { path, reason, .. }) if path == given && *reason == expected),
            "{name}: {answer:?}"
        );
    }
}
