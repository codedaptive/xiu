//! Recovery reports keep earlier successes when a later pending record must be refused.

use super::scratch_dir_tests::ScratchDir;
use crate::batch::{recover_report, Recovered, RecoveryAction, RecoveryReport};
use crate::FilesError;
use std::fs;
use std::path::PathBuf;

const FIRST_ID: &str = "0000000000000000000000000000000000000000000000000000000000000001";
const SECOND_ID: &str = "0000000000000000000000000000000000000000000000000000000000000002";
pub(super) const FIRST_RECORD: &str = ".xiu/batches/0000000000000000000000000000000000000000000000000000000000000001.json";
pub(super) const SECOND_RECORD: &str = ".xiu/batches/0000000000000000000000000000000000000000000000000000000000000002.json";

pub(super) fn pending_records_fixture() -> ScratchDir {
    let dir = ScratchDir::new();
    fs::create_dir_all(dir.path().join(".xiu/batches")).unwrap();
    for (id, record, path, content) in [
        (FIRST_ID, FIRST_RECORD, "first.txt", "new\n"),
        (SECOND_ID, SECOND_RECORD, "second.txt", "other\n"),
    ] {
        fs::write(dir.path().join(path), content).unwrap();
        let json = serde_json::json!({
            "batch_id": id, "state": "pending", "files": [{
                "op": "write", "path": path, "destination": null, "old_content": "6f6c640a",
                "old_hash": "01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee",
                "new_hash": "7aa7a5359173d05b63cfd682e3c38487f3cb4f7f1d60659fe59fab1505977d4c"
            }]
        });
        fs::write(dir.path().join(record), serde_json::to_vec(&json).unwrap()).unwrap();
    }
    dir
}

pub(super) fn assert_partial_report(report: RecoveryReport) {
    assert_eq!(report.recovered, vec![Recovered {
        batch_id: FIRST_ID.to_string(),
        action: RecoveryAction::Undone,
        files: vec![PathBuf::from("first.txt")],
    }]);
    match report.stopped {
        Some(FilesError::Refused { path, reason }) => {
            assert_eq!(path, PathBuf::from("second.txt"));
            assert_eq!(reason, format!(
                "matches neither side of batch record {SECOND_RECORD}; nothing in that batch was touched"
            ));
        }
        other => panic!("expected a refusal, got {other:?}"),
    }
}

#[test]
fn recover_report_cases() {
    let dir = pending_records_fixture();
    let root = dir.path();
    let second_record = fs::read(root.join(SECOND_RECORD)).unwrap();
    assert_partial_report(recover_report(root));
    assert_eq!(fs::read(root.join("first.txt")).unwrap(), b"old\n");
    assert!(!root.join(FIRST_RECORD).exists());
    assert_eq!(fs::read(root.join("second.txt")).unwrap(), b"other\n");
    assert_eq!(fs::read(root.join(SECOND_RECORD)).unwrap(), second_record);
}
