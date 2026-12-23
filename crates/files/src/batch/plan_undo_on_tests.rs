// codechi:test zit
use crate::{plan_undo_on, BatchOutcome, Disk, FileChange, FilesError, MemoryDisk, RecordOp};
use crate::RefusedWhy;
use std::path::Path;

pub(super) const ID: &str = "4bb24efc9641afc5ded1ca77eabb6e2fcf062d2112ccd61bd8bd6acd89180bae";
pub(super) const OLD: &str = "01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee";
pub(super) const NEW: &str = "7aa7a5359173d05b63cfd682e3c38487f3cb4f7f1d60659fe59fab1505977d4c";

pub(super) fn write_record_fixture(disk: &dyn Disk, root: &Path, id: &str, state: &str) -> Vec<u8> {
    let record = format!(r#"{{"batch_id":"{id}","state":"{state}","files":[{{"op":"write","path":"a.txt","destination":null,"old_content":"6f6c640a","old_hash":"{OLD}","new_hash":"{NEW}"}}]}}"#).into_bytes();
    disk.create_dir_all(&root.join(".xiu/batches")).unwrap();
    disk.write_new(&root.join(format!(".xiu/batches/{id}.json")), &record).unwrap();
    record
}

#[test]
fn plan_undo_on_cases() {
    let disk = MemoryDisk::new();
    let root = Path::new("/repo");
    disk.create_dir_all(root).unwrap();
    write_record_fixture(&disk, root, ID, "done");
    let file = root.join("a.txt");
    disk.write_new(&file, b"new\n").unwrap();
    assert_eq!(plan_undo_on(&disk, root, None, ID).unwrap(), BatchOutcome {
        batch_id: ID.into(),
        files: vec![FileChange {
            op: RecordOp::Write, path: "a.txt".into(), destination: None,
            old_hash: Some(NEW.into()), new_hash: Some(OLD.into()),
        }],
        already_done: false,
    });
    assert_eq!(disk.read(&file).unwrap(), b"new\n");
    disk.remove_file(&file).unwrap();
    disk.write_new(&file, b"old\n").unwrap();
    assert_eq!(plan_undo_on(&disk, root, None, ID).unwrap(), BatchOutcome {
        batch_id: ID.into(), files: vec![], already_done: true,
    });
    disk.append(&file, b"other").unwrap();
    assert!(matches!(plan_undo_on(&disk, root, None, ID),
        Err(FilesError::Stale { path, .. }) if path == Path::new("a.txt")));
    assert!(matches!(plan_undo_on(&disk, root, Some("inside"), ID),
        Err(FilesError::Refused { path, why: RefusedWhy::OutsideWalls, .. }) if path == Path::new("a.txt")));
    assert_eq!(disk.read(&file).unwrap(), b"old\nother");
}
