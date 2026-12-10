//! recover: no `.xiu` and a finished batch's record both leave nothing to recover, and the record stays.

mod integration {
    use super::super::recover;
    use crate::scratch_dir_tests::ScratchDir;
    use std::fs;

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
}
