use super::target_refusal_rows_tests::{assert_answer, rows, snapshot, Answer, Fixture};
use crate::{delete_file_within, TargetOp};
use std::fs;
use std::path::PathBuf;

#[test]
fn delete_file_within_outcomes() {
    for row in rows() {
        let op = TargetOp::Delete;
        let fixture = Fixture::new(&row);
        let mut before = snapshot(&fixture);
        let result = delete_file_within(fixture.root.path(), row.walls, &fixture.path);
        assert_answer(result, row.answers[2], false, &fixture.path, row.name, op);
        if matches!(row.answers[2], Answer::Ok) {
            let location = fixture.root.path().join(&fixture.path);
            assert!(fs::symlink_metadata(location).is_err(), "{} {op:?}: location remains", row.name);
            assert!(before.remove(&(0, PathBuf::from(row.path))).is_some(), "{} {op:?}: fixture missing location", row.name);
        }
        assert_eq!(snapshot(&fixture), before, "{} {op:?}: unexpected tree change", row.name);
    }
}
