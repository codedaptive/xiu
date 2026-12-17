// codechi:test zit
use super::{assert_answer_tests::assert_answer, fixture_tests::Fixture, snapshot_tests::snapshot, target_refusal_rows_tests::rows};
use crate::{check_target, create_atomic_within, delete_file_within, write_atomic_within, TargetOp};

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
