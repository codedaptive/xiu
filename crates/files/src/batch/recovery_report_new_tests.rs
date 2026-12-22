// codechi:test zut
//! RecoveryReport::new carries its recovered, kept and stopped as given.

use super::{Kept, Recovered, RecoveryAction, RecoveryReport};
use crate::FilesError;
use std::path::PathBuf;

#[test]
fn recovery_report_new() {
    let report = RecoveryReport::new(
        vec![Recovered { batch_id: "ab12".to_string(), action: RecoveryAction::Undone, files: vec!["a.txt".into()] }],
        vec![Kept { batch_id: "cd34".to_string(), paths: vec!["out/b.txt".into()], sides: vec![] }],
        Some(FilesError::Missing { path: "x".into() }),
    );
    assert_eq!(
        report.recovered,
        vec![Recovered {
            batch_id: "ab12".to_string(),
            action: RecoveryAction::Undone,
            files: vec![PathBuf::from("a.txt")]
        }]
    );
    assert_eq!(report.kept, vec![Kept { batch_id: "cd34".to_string(), paths: vec![PathBuf::from("out/b.txt")], sides: vec![] }]);
    assert!(matches!(report.stopped, Some(FilesError::Missing { path }) if path.as_os_str() == "x"));
}
