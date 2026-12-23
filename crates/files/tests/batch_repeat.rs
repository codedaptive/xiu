// codechi:test zit
//! SPEC-xiu-surface (a repeated batch is recognised by its id): a completed batch is safe to repeat without writes.

mod support;

mod integration {
    use super::support::{read, records, write, ScratchDir};
    use files::{apply_batch_with_stop_on, hash_bytes, BatchItem, RealDisk};
    use std::fs;

    #[test]
    fn repeat_done_batch_leaves_files_and_record_unchanged() {
        let dir = ScratchDir::new();
        let root = dir.path();
        let cases: [(&str, &[u8], &[u8]); 2] = [
            ("first.txt", b"first old\n", b"first new\n"),
            ("second.txt", b"second old\n", b"second new\n"),
        ];
        for (path, old, _) in cases {
            write(root, path, old);
        }
        let items: Vec<_> = cases.iter().map(|(path, old, new)| BatchItem::Write {
            path: (*path).into(), old_hash: Some(hash_bytes(old)), bytes: new.to_vec(),
        }).collect();
        let canonical = b"repeat two writes";
        let id = hash_bytes(canonical);
        let first = apply_batch_with_stop_on(&RealDisk, root, None, canonical, &items, None).unwrap();
        assert_eq!(first.batch_id, id);
        assert!(!first.already_done);
        for (path, _, new) in cases {
            assert_eq!(read(root, path).as_deref(), Some(new), "{path}");
        }
        let record_path = root.join(".xiu/batches").join(format!("{id}.json"));
        assert_eq!(records(root), [record_path.clone()]);
        let record_before = fs::read(&record_path).unwrap();
        let second = apply_batch_with_stop_on(&RealDisk, root, None, canonical, &items, None).unwrap();
        assert!(second.already_done);
        assert_eq!(second.batch_id, id);
        for (path, _, new) in cases {
            assert_eq!(read(root, path).as_deref(), Some(new), "{path}");
        }
        assert_eq!(records(root), [record_path.clone()]);
        assert_eq!(fs::read(record_path).unwrap(), record_before);
    }
}
