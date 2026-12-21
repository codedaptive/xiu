// codechi:test zit
//! plan_recovery_within with no walls: a pending batch is reported as it would be undone, and a refusal is reported
//! after the earlier successes, with every file and record left as it is.

use super::assert_partial_report::assert_partial_report;
use super::first_record::FIRST_RECORD;
use super::pending_records_fixture::pending_records_fixture;
use super::scratch_dir::ScratchDir;
use super::second_record::SECOND_RECORD;
use crate::{plan_recovery_within, Recovered, RecoveryAction};
use std::fs;
use std::path::PathBuf;

const OLD: &str = "01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee"; // "old\n"
const NEW: &str = "7aa7a5359173d05b63cfd682e3c38487f3cb4f7f1d60659fe59fab1505977d4c"; // "new\n"

#[test]
fn plan_recovery_within_cases() {
    let dir = ScratchDir::new();
    let record = format!(
        r#"{{"batch_id":"p","state":"pending","files":[{{"op":"write","path":"a.txt","destination":null,"old_content":"6f6c640a","old_hash":"{OLD}","new_hash":"{NEW}"}}]}}"#
    );
    let record_file = dir.path().join(".xiu/batches/p.json");
    fs::create_dir_all(dir.path().join(".xiu/batches")).unwrap();
    fs::write(&record_file, &record).unwrap();
    fs::write(dir.path().join("a.txt"), "new\n").unwrap();
    let expected = Recovered { batch_id: "p".to_string(), action: RecoveryAction::Undone, files: vec![PathBuf::from("a.txt")] };
    let report = plan_recovery_within(dir.path(), None);
    assert!(report.stopped.is_none(), "stopped: {:?}", report.stopped);
    assert_eq!(report.recovered, vec![expected]);
    assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), "new\n");
    assert_eq!(fs::read_to_string(&record_file).unwrap(), record);
}

#[test]
fn plan_recovery_within_partial_report_cases() {
    let dir = pending_records_fixture();
    let root = dir.path();
    let paths = ["first.txt", "second.txt", FIRST_RECORD, SECOND_RECORD];
    let before: Vec<_> = paths.iter().map(|path| fs::read(root.join(path)).unwrap()).collect();
    assert_partial_report(plan_recovery_within(root, None));
    let after: Vec<_> = paths.iter().map(|path| fs::read(root.join(path)).unwrap()).collect();
    assert_eq!(after, before);
}
