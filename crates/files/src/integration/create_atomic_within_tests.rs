// codechi:test zit
use super::{answer_tests::Answer, assert_answer_tests::assert_answer, fixture_tests::Fixture, snapshot_tests::snapshot, target_refusal_rows_tests::rows};
use crate::{create_atomic_within, TargetOp};
use std::fs;

#[test]
fn create_atomic_within_outcomes() {
    for row in rows() {
        let op = TargetOp::Create;
        let fixture = Fixture::new(&row);
        let before = snapshot(&fixture);
        let result = create_atomic_within(fixture.root.path(), row.walls, &fixture.path, b"new");
        assert_answer(row.name, op, row.answers[1], vec![(result, &fixture.path)]);
        if matches!(row.answers[1], Answer::Ok) {
            assert_eq!(fs::read(fixture.root.path().join(&fixture.path)).unwrap(), b"new", "{} {op:?}: bytes", row.name);
            if row.name == "missing parent" {
                assert!(fixture.root.path().join("in/a").is_dir(), "{}: first parent", row.name);
                assert!(fixture.root.path().join("in/a/b").is_dir(), "{}: second parent", row.name);
            }
        } else {
            assert_eq!(snapshot(&fixture), before, "{} {op:?}: trees changed", row.name);
        }
    }
}
