// codechi:test zit
use super::{assert_answer::assert_answer, fixture::Fixture, snapshot::snapshot, target_refusal_rows::rows};
use super::scratch_dir::ScratchDir;
use crate::{check_new_folders, check_target, create_atomic_within, delete_file_within, resolve_path, write_atomic_within, FilesError, TargetOp};
use std::path::Path;

#[test]
fn target_resolution_failures() {
    let dir = ScratchDir::new();
    let absent = dir.path().join("absent");
    let nested = dir.path().join("root");
    std::fs::create_dir(&nested).unwrap();
    for (name, root, path, refusal) in [
        ("missing root", absent.as_path(), "new", None),
        ("unreadable parent", dir.path(), "bad\0parent/new", None),
        ("unreadable leaf", dir.path(), "bad\0name", None),
        ("no file name", dir.path(), "..", Some("has no file name")),
        ("missing then climb", dir.path(), "missing/../new", Some("climbs out of its folder with \"..\"")),
        ("above root", nested.as_path(), "../new", Some("outside the repository root: ../new")),
    ] {
        let path = Path::new(path);
        let mut answers = vec![
            check_target(root, None, path, TargetOp::Write),
            check_target(root, None, path, TargetOp::Create),
            check_target(root, None, path, TargetOp::Delete),
            write_atomic_within(root, None, path, b"new"),
            create_atomic_within(root, None, path, b"new"),
            delete_file_within(root, None, path),
        ];
        if name != "unreadable leaf" {
            answers.push(check_new_folders(root, None, path));
        }
        if name == "missing root" || refusal.is_some() {
            answers.push(resolve_path(root, None, path, false).map(drop));
        }
        for (index, answer) in answers.into_iter().enumerate() {
            match (answer, refusal) {
                (Err(FilesError::Disk { path: at, action: "resolve", .. }), None) => {
                    assert_eq!(at, if root == absent { root } else { path }, "{name} {index}");
                }
                (Err(FilesError::Refused { path: at, reason, why }), Some(expected)) => {
                    assert_eq!(at, path, "{name} {index}");
                    assert_eq!(reason, expected, "{name} {index}");
                    if matches!(name, "no file name" | "missing then climb") {
                        assert_eq!(why, crate::RefusedWhy::Other, "{name} {index}");
                    }
                }
                (actual, _) => panic!("{name} {index}: {actual:?}"),
            }
        }
    }
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    assert!(std::fs::read_dir(nested).unwrap().next().is_none());
}

#[test]
fn check_target_outcomes() {
    for row in rows() {
        for (index, op) in [TargetOp::Write, TargetOp::Create, TargetOp::Delete].into_iter().enumerate() {
            let fixture = Fixture::new(&row);
            let before = snapshot(&fixture);
            let checked = check_target(fixture.root.path(), row.walls, &fixture.path, op);
            assert_eq!(snapshot(&fixture), before, "{} {op:?}: check changed a tree", row.name);

            let form = Fixture::new(&row);
            let result = match op {
                TargetOp::Write => write_atomic_within(form.root.path(), row.walls, &form.path, b"new"),
                TargetOp::Create => create_atomic_within(form.root.path(), row.walls, &form.path, b"new"),
                TargetOp::Delete => delete_file_within(form.root.path(), row.walls, &form.path),
            };
            assert_answer(row.name, op, row.answers[index], vec![(checked, &fixture.path), (result, &form.path)]);
        }
    }
}
