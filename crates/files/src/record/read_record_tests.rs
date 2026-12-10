//! read_record: a record parsed, no file as None, bad JSON refused, a folder as a Disk read error.

mod integration {
    use super::super::{read_record, BatchRecord, BatchState};
    use crate::scratch_dir_tests::ScratchDir;
    use crate::FilesError;
    use std::fs;

    #[test]
    fn read_record_cases() {
        let id = "b".repeat(64);
        let record = format!(r#"{{"batch_id":"{id}","state":"done","files":[]}}"#);
        let cases = [
            ("record", Some(record.as_str()), Ok(Some(BatchRecord { batch_id: id.clone(), state: BatchState::Done, files: vec![] }))),
            ("no file", None, Ok(None)),
            ("bad json", Some("{\"batch_id\":"), Err("refused unreadable batch record")),
            ("a folder", Some("folder"), Err("disk read")),
        ];
        for (name, content, expected) in cases {
            let dir = ScratchDir::new();
            let path = dir.path().join("r.json");
            match content {
                Some("folder") => fs::create_dir(&path).unwrap(),
                Some(text) => fs::write(&path, text).unwrap(),
                None => {}
            }
            let outcome = read_record(&path).map_err(|error| match error {
                FilesError::Refused { path: at, reason } if at == path => format!("refused {reason}"),
                FilesError::Disk { path: at, action, .. } if at == path => format!("disk {action}"),
                other => format!("{other:?}"),
            });
            assert_eq!(outcome, expected.map_err(str::to_string), "{name}");
        }
    }
}
