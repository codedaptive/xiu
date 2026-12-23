// codechi:test zit
use super::plan_undo_on_tests::write_record_fixture;
use crate::{plan_recovery_on, Disk, MemoryDisk, Recovered, RecoveryAction};
use std::path::Path;

#[test]
fn plan_recovery_on_cases() {
    let disk = MemoryDisk::new();
    let root = Path::new("/repo");
    disk.create_dir_all(root).unwrap();
    let empty = plan_recovery_on(&disk, root, None);
    assert!(empty.stopped.is_none() && empty.recovered.is_empty() && empty.kept.is_empty());
    let record = write_record_fixture(&disk, root, "p", "pending");
    disk.write_new(&root.join("a.txt"), b"new\n").unwrap();
    let report = plan_recovery_on(&disk, root, None);
    assert!(report.stopped.is_none() && report.kept.is_empty());
    assert_eq!(report.recovered, vec![Recovered {
        batch_id: "p".into(), action: RecoveryAction::Undone, files: vec!["a.txt".into()],
    }]);
    assert_eq!(disk.read(&root.join("a.txt")).unwrap(), b"new\n");
    assert_eq!(disk.read(&root.join(".xiu/batches/p.json")).unwrap(), record);
}
