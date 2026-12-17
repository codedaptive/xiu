// codechi:test zit
use super::{answer_tests::Answer, assert_answer_tests::assert_answer, entry_tests::Entry, fixture_tests::Fixture, snapshot_tests::snapshot, target_refusal_rows_tests::rows};
use crate::{write_atomic_within, TargetOp};
use std::fs;
use std::path::PathBuf;

#[test]
fn write_atomic_within_outcomes() {
    for row in rows() {
        let op = TargetOp::Write;
        let fixture = Fixture::new(&row);
        let before = snapshot(&fixture);
        let result = write_atomic_within(fixture.root.path(), row.walls, &fixture.path, b"new");
        assert_answer(row.name, op, row.answers[0], vec![(result, &fixture.path)]);
        if matches!(row.answers[0], Answer::Ok) {
            let location = fixture.root.path().join(&fixture.path);
            assert_eq!(fs::read(&location).unwrap(), b"new", "{} {op:?}: bytes", row.name);
            if let Some(Entry::Link(target)) = before.get(&(0, PathBuf::from(row.path))) {
                assert!(fs::symlink_metadata(&location).unwrap().file_type().is_symlink(), "{} {op:?}: link removed", row.name);
                assert_eq!(fs::read_link(&location).unwrap(), *target, "{} {op:?}: link target", row.name);
            }
            if row.name == "missing parent" {
                assert!(fixture.root.path().join("in/a").is_dir(), "{}: first parent", row.name);
                assert!(fixture.root.path().join("in/a/b").is_dir(), "{}: second parent", row.name);
            }
        } else {
            assert_eq!(snapshot(&fixture), before, "{} {op:?}: trees changed", row.name);
        }
    }
}

#[cfg(unix)]
#[test]
fn write_atomic_within_keeps_the_target_mode() {
    use super::scratch_dir_tests::ScratchDir;
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;

    let dir = ScratchDir::new();
    let target = dir.path().join("script.sh");
    fs::write(&target, b"echo old\n").unwrap();
    fs::set_permissions(&target, fs::Permissions::from_mode(0o755)).unwrap();

    write_atomic_within(dir.path(), None, Path::new("script.sh"), b"echo new\n").unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"echo new\n");
    assert_eq!(fs::metadata(&target).unwrap().permissions().mode() & 0o777, 0o755);
}
