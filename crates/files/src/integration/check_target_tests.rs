use super::target_refusal_rows_tests::{assert_answer, rows, snapshot, Answer, Fixture};
use crate::{check_target, create_atomic_within, delete_file_within, write_atomic_within, TargetOp};

#[test]
fn check_target_outcomes() {
    for row in rows() {
        for (index, op) in [TargetOp::Write, TargetOp::Create, TargetOp::Delete].into_iter().enumerate() {
            let fixture = Fixture::new(&row);
            let before = snapshot(&fixture);
            let checked = assert_answer(
                check_target(fixture.root.path(), row.walls, &fixture.path, op),
                row.answers[index], true, &fixture.path, row.name, op,
            );
            assert_eq!(snapshot(&fixture), before, "{} {op:?}: check changed a tree", row.name);

            let form = Fixture::new(&row);
            let result = match op {
                TargetOp::Write => write_atomic_within(form.root.path(), row.walls, &form.path, b"new"),
                TargetOp::Create => create_atomic_within(form.root.path(), row.walls, &form.path, b"new"),
                TargetOp::Delete => delete_file_within(form.root.path(), row.walls, &form.path),
            };
            let actual = assert_answer(result, row.answers[index], false, &form.path, row.name, op);
            if !matches!(row.answers[index], Answer::FormOnlyExists | Answer::FormOnlyMissing) {
                assert_eq!(checked, actual, "{} {op:?}: check differs from form", row.name);
            }
        }
    }
}
