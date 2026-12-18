// codechi:test zut
use super::stand_in_runner::StandInRunner;
use crate::typed_calls_with::reachable_with;
use crate::TingError;
use std::path::Path;

#[test]
fn reachable_with_rows() {
    let text = r#"{"id":"src/lib.rs::helper","reached":false,"by":[],"from_outside":false,"files":[],"completeness":{"complete":true,"reasons":[]}}"#;
    let rows = [(Ok(text.to_string()), true), (Err(TingError::NotAvailable), false)];
    for (answer, available) in rows {
        let runner = StandInRunner { answer, calls: Default::default() };
        let result = reachable_with(&runner, Path::new("repo"), "helper");
        let operands = ["helper"].map(String::from);
        assert_eq!(runner.calls.into_inner(), [("repo".into(), "reachable".into(), operands.into(), None)]);
        if available {
            assert!(matches!(result, Ok(crate::Lookup::Answered(value)) if value.id == "src/lib.rs::helper"));
        } else {
            assert_eq!(result, Err(TingError::NotAvailable));
        }
    }
}
