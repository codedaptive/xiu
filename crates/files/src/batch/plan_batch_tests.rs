//! plan_batch: the changes a batch would make, with the files left as they were and no `.xiu` made.

mod integration {
    use super::super::{plan_batch, BatchItem, BatchOutcome};
    use crate::record::{FileChange, RecordOp};
    use crate::scratch_dir_tests::ScratchDir;
    use std::fs;

    const OLD: &str = "01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee"; // "old\n"
    const NEW: &str = "7aa7a5359173d05b63cfd682e3c38487f3cb4f7f1d60659fe59fab1505977d4c"; // "new\n"

    #[test]
    fn plan_batch_cases() {
        let dir = ScratchDir::new();
        fs::write(dir.path().join("a.txt"), "old\n").unwrap();
        let items = [BatchItem::Write { path: "a.txt".into(), old_hash: Some(OLD.into()), bytes: b"new\n".to_vec() }];
        let expected = BatchOutcome {
            batch_id: "4bb24efc9641afc5ded1ca77eabb6e2fcf062d2112ccd61bd8bd6acd89180bae".to_string(),
            files: vec![FileChange {
                op: RecordOp::Write,
                path: "a.txt".into(),
                destination: None,
                old_hash: Some(OLD.into()),
                new_hash: Some(NEW.into()),
            }],
            already_done: false,
        };
        assert_eq!(plan_batch(dir.path(), b"batch", &items).unwrap(), expected);
        assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), "old\n");
        assert!(!dir.path().join(".xiu").exists());
    }
}
