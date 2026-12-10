//! recover: finished records stay, and pending records with escaping paths are refused unchanged.

use super::scratch_dir_tests::ScratchDir;
use crate::batch::recover;
use crate::FilesError;
use std::fs;
use std::path::PathBuf;

const DONE: &str = r#"{"batch_id":"d","state":"done","files":[]}"#;

#[test]
fn recover_cases() {
    let cases = [("no .xiu", None), ("done record", Some(DONE))];
    for (name, record) in cases {
        let dir = ScratchDir::new();
        let record_file = dir.path().join(".xiu/batches/d.json");
        if let Some(text) = record {
            fs::create_dir_all(dir.path().join(".xiu/batches")).unwrap();
            fs::write(&record_file, text).unwrap();
        }
        assert_eq!(recover(dir.path()).unwrap(), vec![], "{name}");
        assert_eq!(fs::read_to_string(&record_file).ok().as_deref(), record, "{name}: record after");
    }
}

#[test]
fn recover_invalid_record_path_cases() {
    let mut failed = Vec::new();
    for name in ["parent path", "absolute path"] {
        if std::panic::catch_unwind(|| {
            let dir = ScratchDir::new();
            let outside = ScratchDir::new();
            let root = dir.path().join("root");
            fs::create_dir_all(root.join(".xiu/batches")).unwrap();
            let absolute = outside.path().join("x.txt");
            let path = match name {
                "parent path" => PathBuf::from("../x.txt"),
                "absolute path" => absolute.clone(),
                _ => unreachable!(),
            };
            let record = serde_json::to_vec(&serde_json::json!({
                "batch_id": "4bb24efc9641afc5ded1ca77eabb6e2fcf062d2112ccd61bd8bd6acd89180bae",
                "state": "pending", "files": [{
                    "op": "write", "path": path, "destination": null, "old_content": "6f6c640a",
                    "old_hash": "01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee", "new_hash": null
                }]
            })).unwrap();
            let record_file = root.join(".xiu/batches/4bb24efc9641afc5ded1ca77eabb6e2fcf062d2112ccd61bd8bd6acd89180bae.json");
            fs::write(&record_file, &record).unwrap();
            let outcome = recover(&root);
            assert_eq!(fs::read(&record_file).ok().as_deref(), Some(record.as_slice()), "{name}: record changed");
            assert!(!dir.path().join("x.txt").exists(), "{name}: parent target written");
            assert!(!absolute.exists(), "{name}: absolute target written");
            match outcome {
                Err(FilesError::Refused { path: found, .. }) => assert_eq!(found, path, "{name}"),
                other => panic!("{name}: expected refused, got {other:?}"),
            }
        }).is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
