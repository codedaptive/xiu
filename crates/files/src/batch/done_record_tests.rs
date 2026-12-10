//! done_record: a done record read; a malformed id, no record and a pending record refused with their reasons.

mod integration {
    use super::super::done_record;
    use crate::record::BatchState;
    use crate::scratch_dir_tests::ScratchDir;
    use crate::FilesError;
    use std::fs;

    const ID: &str = "4bb24efc9641afc5ded1ca77eabb6e2fcf062d2112ccd61bd8bd6acd89180bae";

    #[test]
    fn done_record_cases() {
        let record = |state: &str| format!(r#"{{"batch_id":"{ID}","state":"{state}","files":[]}}"#);
        let cases = [
            ("done", ID, Some(record("done")), Ok(ID)),
            ("upper-case id", "4BB24EFC9641AFC5DED1CA77EABB6E2FCF062D2112CCD61BD8BD6ACD89180BAE", None, Err("no batch record")),
            ("path in id", "../x", None, Err("no batch record")),
            ("no record", ID, None, Err("no batch record")),
            ("pending", ID, Some(record("pending")), Err("the batch is pending; the next call recovers it")),
        ];
        for (name, id, saved, expected) in cases {
            let dir = ScratchDir::new();
            if let Some(text) = saved {
                fs::create_dir_all(dir.path().join(".xiu/batches")).unwrap();
                fs::write(dir.path().join(format!(".xiu/batches/{ID}.json")), text).unwrap();
            }
            let found = done_record(dir.path(), id).map(|record| (record.batch_id, record.state)).map_err(|error| match error {
                FilesError::Refused { reason, .. } => reason,
                other => format!("{other:?}"),
            });
            assert_eq!(found, expected.map(|id| (id.to_string(), BatchState::Done)).map_err(str::to_string), "{name}");
        }
    }
}
