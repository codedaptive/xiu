// codechi:test zit
use super::{answer_tests::Answer, assert_answer_tests::assert_answer, fixture_tests::Fixture, snapshot_tests::snapshot, target_refusal_rows_tests::rows};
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
        assert_answer(row.name, op, row.answers[2], vec![(result, &fixture.path)]);
        if matches!(row.answers[2], Answer::Ok) {
            let location = fixture.root.path().join(&fixture.path);
            assert!(fs::symlink_metadata(location).is_err(), "{} {op:?}: location remains", row.name);
            assert!(before.remove(&(0, PathBuf::from(row.path))).is_some(), "{} {op:?}: fixture missing location", row.name);
        }
        assert_eq!(snapshot(&fixture), before, "{} {op:?}: unexpected tree change", row.name);
    }
}
