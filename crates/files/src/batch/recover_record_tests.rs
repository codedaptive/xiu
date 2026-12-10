//! recover_record: a pending move undone with the temps beside both sides swept and the record deleted; a dry run
//! touches nothing; a file at neither side is refused naming the record, and nothing is touched.

mod integration {
    use super::super::{recover_record, Recovered, RecoveryAction};
    use crate::record::{BatchRecord, BatchState, RecordFile, RecordOp};
    use crate::scratch_dir_tests::ScratchDir;
    use crate::FilesError;
    use std::fs;
    use std::path::PathBuf;

    const ID: &str = "4bb24efc9641afc5ded1ca77eabb6e2fcf062d2112ccd61bd8bd6acd89180bae";
    const OLD: &str = "01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee"; // "old\n"
    const RECORD: &str = ".xiu/batches/4bb24efc9641afc5ded1ca77eabb6e2fcf062d2112ccd61bd8bd6acd89180bae.json";
    const WATCHED: [&str; 5] = ["m.txt", "sub/n.txt", ".m.txt.xiu-tmp-2", "sub/.n.txt.xiu-tmp-1", RECORD];

    #[test]
    fn recover_record_cases() {
        let record = BatchRecord {
            batch_id: ID.to_string(),
            state: BatchState::Pending,
            files: vec![RecordFile {
                op: RecordOp::Move,
                path: "m.txt".into(),
                destination: Some("sub/n.txt".into()),
                old_content: Some("6f6c640a".to_string()),
                old_hash: Some(OLD.to_string()),
                new_hash: None,
            }],
        };
        let killed = [None, Some("old\n"), Some("tmp"), Some("tmp"), Some("{}")];
        let changed = [None, Some("other\n"), Some("tmp"), Some("tmp"), Some("{}")];
        let undone = Recovered {
            batch_id: ID.to_string(),
            action: RecoveryAction::Undone,
            files: vec![PathBuf::from("m.txt"), PathBuf::from("sub/n.txt")],
        };
        let cases = [
            ("undone", killed, false, Ok(undone.clone()), [Some("old\n"), None, None, None, None]),
            ("dry run", killed, true, Ok(undone), killed),
            ("neither side", changed, false, Err(format!("refused sub/n.txt: matches neither side of batch record {RECORD}; nothing in that batch was touched")), changed),
        ];
        for (name, start, dry_run, expected, end) in cases {
            let dir = ScratchDir::new();
            fs::create_dir_all(dir.path().join(".xiu/batches")).unwrap();
            fs::create_dir(dir.path().join("sub")).unwrap();
            for (path, content) in WATCHED.iter().zip(start) {
                if let Some(text) = content {
                    fs::write(dir.path().join(path), text).unwrap();
                }
            }
            let record_file = dir.path().join(RECORD);
            let outcome = recover_record(dir.path(), &record_file, &record, dry_run).map_err(|error| match error {
                FilesError::Refused { path, reason } => {
                    // The scratch folder's name is dropped from the reason, so the expected text is a literal.
                    format!("refused {}: {}", path.display(), reason.replace(&format!("{}/", dir.path().display()), ""))
                }
                other => format!("{other:?}"),
            });
            assert_eq!(outcome, expected, "{name}");
            let found: Vec<_> = WATCHED.iter().map(|path| fs::read_to_string(dir.path().join(path)).ok()).collect();
            assert_eq!(found, end.map(|text| text.map(str::to_string)), "{name}: files after");
        }
    }
}
