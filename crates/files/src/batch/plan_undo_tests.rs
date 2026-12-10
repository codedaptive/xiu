//! plan_undo: a batch already undone plans nothing and says it is already done.

mod integration {
    use super::super::{plan_undo, BatchOutcome};
    use crate::scratch_dir_tests::ScratchDir;
    use std::fs;

    const ID: &str = "4bb24efc9641afc5ded1ca77eabb6e2fcf062d2112ccd61bd8bd6acd89180bae";
    const OLD: &str = "01d09d19c2139a46aebfb577780d123d7396e97201bc7ead210a2ebff8239dee"; // "old\n"
    const NEW: &str = "7aa7a5359173d05b63cfd682e3c38487f3cb4f7f1d60659fe59fab1505977d4c"; // "new\n"

    #[test]
    fn plan_undo_cases() {
        let dir = ScratchDir::new();
        fs::create_dir_all(dir.path().join(".xiu/batches")).unwrap();
        fs::write(
            dir.path().join(format!(".xiu/batches/{ID}.json")),
            format!(
                r#"{{"batch_id":"{ID}","state":"done","files":[{{"op":"write","path":"a.txt","destination":null,"old_content":"6f6c640a","old_hash":"{OLD}","new_hash":"{NEW}"}}]}}"#
            ),
        )
        .unwrap();
        fs::write(dir.path().join("a.txt"), "old\n").unwrap();
        let expected = BatchOutcome { batch_id: ID.to_string(), files: vec![], already_done: true };
        assert_eq!(plan_undo(dir.path(), ID).unwrap(), expected);
    }
}
