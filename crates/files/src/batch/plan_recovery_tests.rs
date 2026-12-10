//! plan_recovery: a pending batch is reported as it would be undone, with its file and record left as they are.

mod integration {
    use super::super::{plan_recovery, Recovered, RecoveryAction};
    use crate::scratch_dir_tests::ScratchDir;
    use std::fs;
    use std::path::PathBuf;

    const OLD: &str = "01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee"; // "old\n"
    const NEW: &str = "7aa7a5359173d05b63cfd682e3c38487f3cb4f7f1d60659fe59fab1505977d4c"; // "new\n"

    #[test]
    fn plan_recovery_cases() {
        let dir = ScratchDir::new();
        let record = format!(
            r#"{{"batch_id":"p","state":"pending","files":[{{"op":"write","path":"a.txt","destination":null,"old_content":"6f6c640a","old_hash":"{OLD}","new_hash":"{NEW}"}}]}}"#
        );
        let record_file = dir.path().join(".xiu/batches/p.json");
        fs::create_dir_all(dir.path().join(".xiu/batches")).unwrap();
        fs::write(&record_file, &record).unwrap();
        fs::write(dir.path().join("a.txt"), "new\n").unwrap();
        let expected = Recovered { batch_id: "p".to_string(), action: RecoveryAction::Undone, files: vec![PathBuf::from("a.txt")] };
        assert_eq!(plan_recovery(dir.path()).unwrap(), vec![expected]);
        assert_eq!(fs::read_to_string(dir.path().join("a.txt")).unwrap(), "new\n");
        assert_eq!(fs::read_to_string(&record_file).unwrap(), record);
    }
}
