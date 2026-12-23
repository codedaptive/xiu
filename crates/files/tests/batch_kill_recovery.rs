// codechi:test zit
//! ACCEPT A7: a killed batch is undone and its pending record removed.

mod support;

mod integration {
    use super::support::{read, records, temp_files, write, ScratchDir};
    use files::{apply_batch_with_stop_on, hash_bytes, recover_on, BatchItem, RealDisk, RecoveryAction, StopHook};
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    struct ExitAfterTwo;

    impl StopHook for ExitAfterTwo {
        fn after_item(&self, done: usize) {
            if done == 2 {
                std::process::exit(9);
            }
        }
    }

    const CANONICAL: &[u8] = b"A7 four writes";
    const FILES: [(&str, &[u8], &[u8]); 4] = [
        ("one.txt", b"old one\n", b"new one\n"),
        ("two.txt", b"old two\n", b"new two\n"),
        ("three.txt", b"old three\n", b"new three\n"),
        ("four.txt", b"old four\n", b"new four\n"),
    ];

    #[test]
    fn killed_batch_is_recovered() {
        if let Some(root) = std::env::var_os("XIU_FILES_ZIT_CHILD") {
            let items: Vec<_> = FILES.iter().map(|(path, old, new)| BatchItem::Write {
                path: (*path).into(), old_hash: Some(hash_bytes(old)), bytes: new.to_vec(),
            }).collect();
            apply_batch_with_stop_on(&RealDisk, Path::new(&root), None, CANONICAL, &items, Some(&ExitAfterTwo)).unwrap();
            return;
        }
        let dir = ScratchDir::new();
        let root = dir.path();
        for (path, old, _) in FILES {
            write(root, path, old);
        }
        let status = Command::new(std::env::current_exe().unwrap())
            .args(["integration::killed_batch_is_recovered", "--exact", "--nocapture", "--test-threads=1"])
            .env("XIU_FILES_ZIT_CHILD", root)
            .output().unwrap().status;
        assert_eq!(status.code(), Some(9));
        for (index, (path, old, new)) in FILES.iter().enumerate() {
            assert_eq!(read(root, path).as_deref(), Some(if index < 2 { *new } else { *old }), "{path}");
        }
        let id = hash_bytes(CANONICAL);
        let record = root.join(".xiu/batches").join(format!("{id}.json"));
        assert_eq!(records(root), [record.clone()]);
        let json: serde_json::Value = serde_json::from_slice(&fs::read(record).unwrap()).unwrap();
        assert_eq!(json["state"], "pending");
        assert_eq!(read(root, ".xiu/.gitignore").as_deref(), Some(&b"*\n"[..]));
        write(root, ".one.txt.xiu-tmp-orphan", b"partial");
        let report = recover_on(&RealDisk, root, None);
        assert!(report.stopped.is_none(), "stopped: {:?}", report.stopped);
        let recovered = report.recovered;
        assert_eq!(recovered.len(), 1);
        assert_eq!(recovered[0].batch_id, id);
        assert_eq!(recovered[0].action, RecoveryAction::Undone);
        let mut paths = recovered[0].files.clone();
        paths.sort();
        assert_eq!(paths, [PathBuf::from("one.txt"), PathBuf::from("two.txt")]);
        for (path, old, _) in FILES {
            assert_eq!(read(root, path).as_deref(), Some(old), "{path}");
        }
        assert!(records(root).is_empty());
        assert!(temp_files(root).is_empty());
        let repeat = recover_on(&RealDisk, root, None);
        assert!(repeat.stopped.is_none(), "stopped: {:?}", repeat.stopped);
        assert!(repeat.recovered.is_empty());
    }
}
