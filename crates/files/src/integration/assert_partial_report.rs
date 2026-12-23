use super::first_id::FIRST_ID;
use super::second_record::SECOND_RECORD;
use crate::{FilesError, Recovered, RecoveryAction, RecoveryReport};
use std::path::PathBuf;

pub(super) fn assert_partial_report(report: RecoveryReport) {
    assert_eq!(report.recovered, vec![Recovered {
        batch_id: FIRST_ID.to_string(),
        action: RecoveryAction::Undone,
        files: vec![PathBuf::from("first.txt")],
    }]);
    match report.stopped {
        Some(FilesError::Refused { path, reason, .. }) => {
            assert_eq!(path, PathBuf::from("second.txt"));
            assert_eq!(reason, format!(
                "matches neither side of batch record {SECOND_RECORD}; nothing in that batch was touched"
            ));
        }
        other => panic!("expected a refusal, got {other:?}"),
    }
}
