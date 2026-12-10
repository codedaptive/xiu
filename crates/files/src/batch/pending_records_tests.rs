//! pending_records: only pending `*.json` records, in path order; no folder is empty; a bad record is refused.

mod integration {
    use super::super::pending_records;
    use crate::scratch_dir_tests::ScratchDir;
    use crate::FilesError;
    use std::fs;
    use std::path::PathBuf;

    #[test]
    fn pending_records_cases() {
        let pending = |id: &str| format!(r#"{{"batch_id":"{id}","state":"pending","files":[]}}"#);
        let done = r#"{"batch_id":"d","state":"done","files":[]}"#.to_string();
        let cases = [
            ("no folder", None, Ok(vec![])),
            (
                "pending only, sorted",
                Some(vec![("b.json", pending("b")), ("a.json", pending("a")), ("d.json", done), ("c.tmp", pending("c"))]),
                Ok(vec![("a.json", "a"), ("b.json", "b")]),
            ),
            ("unreadable", Some(vec![("x.json", "{".to_string())]), Err("refused x.json: unreadable batch record")),
        ];
        for (name, files, expected) in cases {
            let dir = ScratchDir::new();
            let folder = dir.path().join(".xiu/batches");
            if let Some(files) = files {
                fs::create_dir_all(&folder).unwrap();
                for (file, text) in files {
                    fs::write(folder.join(file), text).unwrap();
                }
            }
            let found = pending_records(dir.path()).map_err(|error| match error {
                FilesError::Refused { path, reason } => {
                    format!("refused {}: {reason}", path.strip_prefix(&folder).unwrap().display())
                }
                other => format!("{other:?}"),
            });
            let expected: Result<Vec<(PathBuf, String)>, String> = expected
                .map(|records| records.into_iter().map(|(file, id)| (folder.join(file), id.to_string())).collect())
                .map_err(str::to_string);
            let found = found.map(|records| records.into_iter().map(|(path, record)| (path, record.batch_id)).collect());
            assert_eq!(found, expected, "{name}");
        }
    }
}
