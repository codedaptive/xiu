//! undo_batch: a file changed since the batch is Stale against the record's new hash, and nothing is touched.

mod integration {
    use super::super::undo_batch;
    use crate::scratch_dir_tests::ScratchDir;
    use crate::FilesError;
    use std::fs;
    use std::path::PathBuf;

    const ID: &str = "4bb24efc9641afc5ded1ca77eabb6e2fcf062d2112ccd61bd8bd6acd89180bae";
    const OLD: &str = "01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee"; // "old\n"
    const NEW: &str = "7aa7a5359173d05b63cfd682e3c38487f3cb4f7f1d60659fe59fab1505977d4c"; // "new\n"
    const OTHER: &str = "7e4fa2eb8c7ac089739d5defc4489fad68a100d92082ca35c6b40a4524821f87"; // "other\n"

    #[test]
    fn undo_batch_cases() {
        let dir = ScratchDir::new();
        fs::create_dir_all(dir.path().join(".xiu/batches")).unwrap();
        let file = |path: &str| {
            format!(
                r#"{{"op":"write","path":"{path}","destination":null,"old_content":"6f6c640a","old_hash":"{OLD}","new_hash":"{NEW}"}}"#
            )
        };
        let record = format!(r#"{{"batch_id":"{ID}","state":"done","files":[{},{}]}}"#, file("a.txt"), file("b.txt"));
        fs::write(dir.path().join(format!(".xiu/batches/{ID}.json")), &record).unwrap();
        fs::write(dir.path().join("a.txt"), "new\n").unwrap();
        fs::write(dir.path().join("b.txt"), "other\n").unwrap();
        match undo_batch(dir.path(), ID) {
            Err(FilesError::Stale { path, expected, found }) => {
                assert_eq!((path, expected, found), (PathBuf::from("b.txt"), Some(NEW.to_string()), Some(OTHER.to_string())));
            }
            other => panic!("expected stale, got {other:?}"),
        }
        assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), "new\n");
        assert_eq!(fs::read_to_string(dir.path().join(format!(".xiu/batches/{ID}.json"))).unwrap(), record);
    }
}
