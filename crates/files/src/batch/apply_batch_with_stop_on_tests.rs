// codechi:test zit
use crate::{
    apply_batch_with_stop_on, hash_bytes, BatchItem, BatchOutcome, Disk, FileChange, FilesError, MemoryDisk,
    RecordOp, StopHook,
};
use std::cell::RefCell;
use std::io::ErrorKind;
use crate::RefusedWhy;
use std::path::Path;

struct Recorder<'a> {
    disk: &'a dyn Disk,
    calls: RefCell<Vec<(usize, usize)>>,
}

impl StopHook for Recorder<'_> {
    fn after_item(&self, done: usize) {
        let written = ["/repo/in/x", "/repo/out/x"].iter()
            .filter(|path| self.disk.read(Path::new(path)).is_ok_and(|bytes| bytes == b"new\n"))
            .count();
        self.calls.borrow_mut().push((done, written));
    }
}

#[test]
fn apply_batch_with_stop_on_cases() {
    let items = ["in/x", "out/x"].map(|path| BatchItem::Write {
        path: path.into(), old_hash: None, bytes: b"new\n".to_vec(),
    });
    for (name, walls, hook) in [("plain", None, false), ("refused", Some("in"), false), ("hook", None, true)] {
        let disk = MemoryDisk::new();
        let root = Path::new("/repo");
        disk.create_dir_all(&root.join("in")).unwrap();
        disk.create_dir(&root.join("out")).unwrap();
        let recorder = Recorder { disk: &disk, calls: RefCell::new(Vec::new()) };
        let stop: Option<&dyn StopHook> = if hook { Some(&recorder) } else { None };
        let result = apply_batch_with_stop_on(&disk, root, walls, b"batch", &items, stop);
        if walls.is_some() {
            assert!(matches!(result, Err(FilesError::Refused { path, reason, why: RefusedWhy::OutsideWalls })
                if path == Path::new("out/x") && reason == "outside the zone walls: out/x"), "{name}");
            for path in ["in/x", "out/x", ".xiu"] {
                assert_eq!(disk.symlink_metadata(&root.join(path)).unwrap_err().kind(), ErrorKind::NotFound, "{path}");
            }
            continue;
        }
        assert_eq!(result.unwrap(), BatchOutcome {
            batch_id: "4bb24efc9641afc5ded1ca77eabb6e2fcf062d2112ccd61bd8bd6acd89180bae".into(),
            files: vec![
                FileChange { op: RecordOp::Write, path: "in/x".into(), destination: None,
                    old_hash: None, new_hash: Some(hash_bytes(b"new\n")) },
                FileChange { op: RecordOp::Write, path: "out/x".into(), destination: None,
                    old_hash: None, new_hash: Some(hash_bytes(b"new\n")) },
            ],
            already_done: false,
        }, "{name}");
        if hook {
            assert_eq!(recorder.calls.into_inner(), [(1, 1), (2, 2)]);
        }
        for path in ["in/x", "out/x"] {
            assert_eq!(disk.read(&root.join(path)).unwrap(), b"new\n", "{name}: {path}");
        }
    }
}
