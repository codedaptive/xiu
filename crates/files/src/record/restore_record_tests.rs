//! restore_record: a write, a create, a delete and a move put back; a repeat, a Stale and a dry run touch nothing.

mod integration {
    use super::super::{restore_record, BatchRecord, BatchState, FileChange, RecordFile, RecordOp};
    use crate::scratch_dir_tests::ScratchDir;
    use crate::FilesError;
    use std::fs;
    use std::path::{Path, PathBuf};

    const OLD: &str = "01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee"; // "old\n"
    const NEW: &str = "7aa7a5359173d05b63cfd682e3c38487f3cb4f7f1d60659fe59fab1505977d4c"; // "new\n"
    const OTHER: &str = "7e4fa2eb8c7ac089739d5defc4489fad68a100d92082ca35c6b40a4524821f87"; // "other\n"
    const FILES: [&str; 5] = ["w.txt", "c.txt", "d.txt", "m.txt", "sub/n.txt"];

    fn file(op: RecordOp, path: &str, destination: Option<&str>, old: bool, new_hash: Option<&str>) -> RecordFile {
        RecordFile {
            op,
            path: PathBuf::from(path),
            destination: destination.map(PathBuf::from),
            old_content: old.then(|| "6f6c640a".to_string()),
            old_hash: old.then(|| OLD.to_string()),
            new_hash: new_hash.map(str::to_string),
        }
    }

    fn change(op: RecordOp, path: &str, old_hash: Option<&str>, new_hash: Option<&str>) -> FileChange {
        FileChange {
            op,
            path: PathBuf::from(path),
            destination: None,
            old_hash: old_hash.map(str::to_string),
            new_hash: new_hash.map(str::to_string),
        }
    }

    fn disk(root: &Path) -> Vec<Option<String>> {
        FILES.iter().map(|path| fs::read_to_string(root.join(path)).ok()).collect()
    }

    #[test]
    fn restore_record_cases() {
        let record = BatchRecord {
            batch_id: "c".repeat(64),
            state: BatchState::Done,
            files: vec![
                file(RecordOp::Write, "w.txt", None, true, Some(NEW)),
                file(RecordOp::Write, "c.txt", None, false, Some(NEW)),
                file(RecordOp::Delete, "d.txt", None, true, None),
                file(RecordOp::Move, "m.txt", Some("sub/n.txt"), true, None),
            ],
        };
        let after_batch = [Some("new\n"), Some("new\n"), None, None, Some("old\n")];
        let before_batch = [Some("old\n"), None, Some("old\n"), Some("old\n"), None];
        let restored = vec![
            change(RecordOp::Write, "w.txt", Some(NEW), Some(OLD)),
            change(RecordOp::Write, "d.txt", None, Some(OLD)),
            change(RecordOp::Write, "m.txt", None, Some(OLD)),
            change(RecordOp::Delete, "c.txt", Some(NEW), None),
            change(RecordOp::Delete, "sub/n.txt", Some(OLD), None),
        ];
        let w_changed = [Some("other\n"), Some("new\n"), None, None, Some("old\n")];
        let cases = [
            ("restore", after_batch, false, Ok(restored.clone()), before_batch),
            ("dry run", after_batch, true, Ok(restored), after_batch),
            ("repeat", before_batch, false, Ok(vec![]), before_batch),
            ("w.txt changed since", w_changed, false, Err(("w.txt", Some(NEW), Some(OTHER))), w_changed),
        ];
        for (name, start, dry_run, expected, end) in cases {
            let dir = ScratchDir::new();
            fs::create_dir(dir.path().join("sub")).unwrap();
            for (path, content) in FILES.iter().zip(start) {
                if let Some(text) = content {
                    fs::write(dir.path().join(path), text).unwrap();
                }
            }
            let outcome = restore_record(dir.path(), &record, dry_run).map_err(|error| match error {
                FilesError::Stale { path, expected, found } => (path, expected, found),
                other => panic!("{name}: {other:?}"),
            });
            let expected = expected.map_err(|(path, want, found): (&str, Option<&str>, Option<&str>)| {
                (PathBuf::from(path), want.map(str::to_string), found.map(str::to_string))
            });
            assert_eq!(outcome, expected, "{name}");
            assert_eq!(disk(dir.path()), end.map(|text| text.map(str::to_string)), "{name}: files after");
        }
    }
}
