// codechi:test zut
use super::stand_in_runner::StandInRunner;
use crate::typed_calls_with::references_with;
use crate::TingError;
use std::path::Path;

#[test]
fn references_with_rows() {
    let text = r#"{"id":"src/lib.rs::helper","places":[],"files":[],"completeness":{"complete":true,"reasons":[]}}"#;
    let rows = [(Ok(text.to_string()), true), (Err(TingError::NotAvailable), false)];
    for (answer, available) in rows {
        let runner = StandInRunner { answer, calls: Default::default() };
        let result = references_with(&runner, Path::new("repo"), "helper");
        let operands = ["helper"].map(String::from);
        assert_eq!(runner.calls.into_inner(), [("repo".into(), "references".into(), operands.into(), None)]);
        if available {
            assert!(matches!(result, Ok(crate::Lookup::Answered(value)) if value.id == "src/lib.rs::helper"));
        } else {
            assert_eq!(result, Err(TingError::NotAvailable));
        }
    }
}
