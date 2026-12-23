// codechi:test zit
//! ACCEPT A8: undo restores a completed write, move and delete.

mod support;

mod integration {
    use super::support::{read, records, write, ScratchDir};
    use files::{apply_batch_with_stop_on, hash_bytes, plan_undo_on, undo_batch_on, BatchItem, RealDisk};
    use std::fs;
    use std::path::PathBuf;

    #[test]
    fn undo_finished_batch_and_repeat() {
        let dir = ScratchDir::new();
        let root = dir.path();
        let originals: [(&str, &[u8]); 3] = [
            ("u1.txt", b"first old\n"), ("u2.txt", b"second old\n"),
            ("u3.txt", b"third old\n"),
        ];
        for (path, bytes) in originals {
            write(root, path, bytes);
        }
        let items = [
            BatchItem::Write { path: "u1.txt".into(), old_hash: Some(hash_bytes(b"first old\n")), bytes: b"first new\n".to_vec() },
            BatchItem::Move { path: "u2.txt".into(), destination: "moved/u2.txt".into(), old_hash: Some(hash_bytes(b"second old\n")) },
            BatchItem::Delete { path: "u3.txt".into(), old_hash: Some(hash_bytes(b"third old\n")) },
        ];
        let canonical = b"A8 write move delete";
        let id = hash_bytes(canonical);
        let applied = apply_batch_with_stop_on(&RealDisk, root, None, canonical, &items, None).unwrap();
        assert_eq!(applied.batch_id, id);
        assert!(!applied.already_done);
        assert_eq!(read(root, "u1.txt").as_deref(), Some(&b"first new\n"[..]));
        assert_eq!(read(root, "u2.txt"), None);
        assert_eq!(read(root, "moved/u2.txt").as_deref(), Some(&b"second old\n"[..]));
        assert_eq!(read(root, "u3.txt"), None);
        let record = root.join(".xiu/batches").join(format!("{id}.json"));
        assert_eq!(records(root), [record.clone()]);
        let record_before = fs::read(&record).unwrap();
        let json: serde_json::Value = serde_json::from_slice(&record_before).unwrap();
        assert_eq!(json["state"], "done");

        let plan = plan_undo_on(&RealDisk, root, None, &id).unwrap();
        assert_eq!(plan.batch_id, id);
        assert!(!plan.already_done);
        let mut paths: Vec<_> = plan.files.iter().map(|change| change.path.clone()).collect();
        paths.sort();
        assert_eq!(paths, [PathBuf::from("moved/u2.txt"), PathBuf::from("u1.txt"), PathBuf::from("u2.txt"), PathBuf::from("u3.txt")]);
        assert_eq!(fs::read(&record).unwrap(), record_before);
        assert_eq!(read(root, "u1.txt").as_deref(), Some(&b"first new\n"[..]));
        assert_eq!(read(root, "u2.txt"), None);
        assert_eq!(read(root, "moved/u2.txt").as_deref(), Some(&b"second old\n"[..]));
        assert_eq!(read(root, "u3.txt"), None);

        let undone = undo_batch_on(&RealDisk, root, None, &id).unwrap();
        assert_eq!(undone.batch_id, id);
        assert!(!undone.already_done);
        for (path, bytes) in originals {
            assert_eq!(read(root, path).as_deref(), Some(bytes), "{path}");
        }
        assert_eq!(read(root, "moved/u2.txt"), None);
        assert_eq!(records(root), [record.clone()]);
        let after_undo = fs::read(&record).unwrap();
        let repeated = undo_batch_on(&RealDisk, root, None, &id).unwrap();
        assert_eq!(repeated.batch_id, id);
        assert!(repeated.already_done);
        assert!(repeated.files.is_empty());
        for (path, bytes) in originals {
            assert_eq!(read(root, path).as_deref(), Some(bytes), "{path}");
        }
        assert_eq!(read(root, "moved/u2.txt"), None);
        assert_eq!(fs::read(record).unwrap(), after_undo);
    }
}
