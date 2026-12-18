// codechi:test zut
use super::stand_in_runner::StandInRunner;
use crate::typed_calls_with::orphaned_by_with;
use crate::TingError;
use std::path::Path;

#[test]
fn orphaned_by_with_rows() {
    let text = r#"{"ids":["src/lib.rs::caller","src/lib.rs::other"],"orphaned":[],"files":[],"completeness":{"complete":true,"reasons":[]}}"#;
    let rows = [(Ok(text.to_string()), true), (Err(TingError::NotAvailable), false)];
    for (answer, available) in rows {
        let runner = StandInRunner { answer, calls: Default::default() };
        let result = orphaned_by_with(&runner, Path::new("repo"), &["caller", "other"]);
        let operands = ["caller", "other"].map(String::from);
        assert_eq!(runner.calls.into_inner(), [("repo".into(), "orphaned-by".into(), operands.into(), None)]);
        if available {
            assert!(matches!(result, Ok(crate::Lookup::Answered(value)) if value.ids == ["src/lib.rs::caller", "src/lib.rs::other"]));
        } else {
            assert_eq!(result, Err(TingError::NotAvailable));
        }
    }
}
