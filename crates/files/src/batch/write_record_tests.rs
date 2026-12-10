//! write_record: the record saved where it lives, `.xiu/.gitignore` created holding `*` and an existing one kept.

mod integration {
    use super::super::write_record;
    use crate::record::{BatchRecord, BatchState};
    use crate::scratch_dir_tests::ScratchDir;
    use std::fs;

    #[test]
    fn write_record_cases() {
        let id = "4bb24efc9641afc5ded1ca77eabb6e2fcf062d2112ccd61bd8bd6acd89180bae";
        let record = BatchRecord { batch_id: id.to_string(), state: BatchState::Done, files: vec![] };
        let cases = [
            ("no .xiu", None, "*\n"),
            ("gitignore kept", Some("keep\n"), "keep\n"),
        ];
        for (name, gitignore, expected_gitignore) in cases {
            let dir = ScratchDir::new();
            if let Some(text) = gitignore {
                fs::create_dir(dir.path().join(".xiu")).unwrap();
                fs::write(dir.path().join(".xiu/.gitignore"), text).unwrap();
            }
            write_record(dir.path(), &record).unwrap();
            let saved = fs::read(dir.path().join(format!(".xiu/batches/{id}.json"))).unwrap();
            let json: serde_json::Value = serde_json::from_slice(&saved).unwrap();
            assert_eq!(json, serde_json::json!({"batch_id": id, "state": "done", "files": []}), "{name}");
            assert_eq!(fs::read_to_string(dir.path().join(".xiu/.gitignore")).unwrap(), expected_gitignore, "{name}");
        }
    }
}
