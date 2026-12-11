use super::target_refusal_rows_tests::{assert_answer, rows, snapshot, Answer, Fixture};
use crate::{create_atomic_within, TargetOp};
use std::fs;

#[test]
fn create_atomic_within_outcomes() {
    for row in rows() {
        let op = TargetOp::Create;
        let fixture = Fixture::new(&row);
        let before = snapshot(&fixture);
        let result = create_atomic_within(fixture.root.path(), row.walls, &fixture.path, b"new");
        assert_answer(result, row.answers[1], false, &fixture.path, row.name, op);
        if matches!(row.answers[1], Answer::Ok) {
            assert_eq!(fs::read(fixture.root.path().join(&fixture.path)).unwrap(), b"new", "{} {op:?}: bytes", row.name);
        } else {
            assert_eq!(snapshot(&fixture), before, "{} {op:?}: trees changed", row.name);
        }
    }
}
