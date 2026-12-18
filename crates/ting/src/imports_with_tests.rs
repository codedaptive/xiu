// codechi:test zut
use super::stand_in_runner::StandInRunner;
use crate::typed_calls_with::imports_with;
use crate::TingError;
use std::path::Path;

#[test]
fn imports_with_rows() {
    let text = r#"{"file":"src/lib.rs","hash":"abc","stale":false,"imports":[{"line":2,"text":"use regex;","names":["regex"],"from":""}]}"#;
    let rows = [(Ok(text.to_string()), true), (Err(TingError::NotAvailable), false)];
    for (answer, available) in rows {
        let runner = StandInRunner { answer, calls: Default::default() };
        let result = imports_with(&runner, Path::new("repo"), "src/lib.rs");
        let operands = ["src/lib.rs"].map(String::from);
        assert_eq!(runner.calls.into_inner(), [("repo".into(), "imports".into(), operands.into(), None)]);
        if available {
            assert!(matches!(result, Ok(crate::ImportsAnswer::Found(value)) if value.imports[0].line == 2));
        } else {
            assert_eq!(result, Err(TingError::NotAvailable));
        }
    }
}
