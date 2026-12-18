// codechi:test zut
use super::stand_in_runner::StandInRunner;
use crate::typed_calls_with::inline_check_with;
use crate::TingError;
use std::path::Path;

#[test]
fn inline_check_with_rows() {
    let text = r#"{"id":"src/lib.rs::Thing","unsupported":"Thing is a struct, not a function or method.","indexState":[]}"#;
    let rows = [(Ok(text.to_string()), true), (Err(TingError::NotAvailable), false)];
    for (answer, available) in rows {
        let runner = StandInRunner { answer, calls: Default::default() };
        let result = inline_check_with(&runner, Path::new("repo"), "Thing");
        let operands = ["Thing"].map(String::from);
        assert_eq!(runner.calls.into_inner(), [("repo".into(), "inline-check".into(), operands.into(), None)]);
        if available {
            assert!(matches!(result, Ok(crate::InlineCheckLookup::Unsupported { id, .. }) if id.as_deref() == Some("src/lib.rs::Thing")));
        } else {
            assert_eq!(result, Err(TingError::NotAvailable));
        }
    }
}
