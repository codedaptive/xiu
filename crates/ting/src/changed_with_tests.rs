// codechi:test zut
use super::stand_in_runner::StandInRunner;
use crate::typed_calls_with::changed_with;
use crate::TingError;
use std::path::Path;

#[test]
fn changed_with_rows() {
    let text = r#"{"accepted":["src/a.rs","src/b.rs"]}"#;
    let rows = [(Ok(text.to_string()), true), (Err(TingError::NotAvailable), false)];
    for (answer, available) in rows {
        let runner = StandInRunner { answer, calls: Default::default() };
        let result = changed_with(&runner, Path::new("repo"), &["src/a.rs", "src/b.rs"]);
        let operands = ["src/a.rs", "src/b.rs"].map(String::from);
        assert_eq!(runner.calls.into_inner(), [("repo".into(), "changed".into(), operands.into(), None)]);
        if available {
            assert!(matches!(result, Ok(value) if value.accepted == ["src/a.rs", "src/b.rs"]));
        } else {
            assert_eq!(result, Err(TingError::NotAvailable));
        }
    }
}
