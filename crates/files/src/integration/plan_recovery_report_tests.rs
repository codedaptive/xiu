//! Planning recovery reports earlier successes and the stop without changing disk.

use super::recover_report_tests::{assert_partial_report, pending_records_fixture, FIRST_RECORD, SECOND_RECORD};
use crate::batch::plan_recovery_report;
use std::fs;

#[test]
fn plan_recovery_report_cases() {
    let dir = pending_records_fixture();
    let root = dir.path();
    let paths = ["first.txt", "second.txt", FIRST_RECORD, SECOND_RECORD];
    let before: Vec<_> = paths.iter().map(|path| fs::read(root.join(path)).unwrap()).collect();
    assert_partial_report(plan_recovery_report(root));
    let after: Vec<_> = paths.iter().map(|path| fs::read(root.join(path)).unwrap()).collect();
    assert_eq!(after, before);
}
