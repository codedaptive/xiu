// codechi:test zit
use super::plan_undo_on_tests::write_record_fixture;
use crate::{recover_on, Disk, Kept, KeptOp, KeptSide, MemoryDisk, Recovered, RecoveryAction};
use std::io::ErrorKind;
use std::path::Path;

#[test]
fn recover_on_cases() {
    for (state, walls) in [("pending", None), ("done", None), ("pending", Some("in"))] {
        let disk = MemoryDisk::new();
        let root = Path::new("/repo");
        disk.create_dir_all(root).unwrap();
        let record = write_record_fixture(&disk, root, "p", state);
        let path = root.join(".xiu/batches/p.json");
        disk.write_new(&root.join("a.txt"), b"new\n").unwrap();
        let report = recover_on(&disk, root, walls);
        assert!(report.stopped.is_none(), "{state} {walls:?}: {:?}", report.stopped);
        if walls.is_some() {
            assert_eq!(report.kept, vec![Kept {
                batch_id: "p".into(), paths: vec!["a.txt".into()],
                sides: vec![KeptSide { path: "a.txt".into(), link: false, op: KeptOp::Write }],
            }]);
        } else {
            assert!(report.kept.is_empty());
        }
        if state == "pending" && walls.is_none() {
            assert_eq!(report.recovered, vec![Recovered {
                batch_id: "p".into(), action: RecoveryAction::Undone, files: vec!["a.txt".into()],
            }]);
            assert_eq!(disk.read(&root.join("a.txt")).unwrap(), b"old\n");
            assert_eq!(disk.symlink_metadata(&path).unwrap_err().kind(), ErrorKind::NotFound);
        } else {
            assert!(report.recovered.is_empty());
            assert_eq!(disk.read(&root.join("a.txt")).unwrap(), b"new\n");
            assert_eq!(disk.read(&path).unwrap(), record);
        }
    }
}
