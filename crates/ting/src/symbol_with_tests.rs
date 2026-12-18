// codechi:test zut
use super::stand_in_runner::StandInRunner;
use crate::typed_calls_with::symbol_with;
use crate::TingError;
use std::path::Path;

#[test]
fn symbol_with_rows() {
    let text = r#"{"id":"src/lib.rs::check","name":"check","kind":"function","file":"src/lib.rs","start_line":3,"end_line":5,"start_byte":20,"end_byte":61,"hash":"abc","source":"fn check() {}"}"#;
    let rows = [(Ok(text.to_string()), true), (Err(TingError::NotAvailable), false)];
    for (answer, available) in rows {
        let runner = StandInRunner { answer, calls: Default::default() };
        let result = symbol_with(&runner, Path::new("repo"), "check");
        let operands = ["check"].map(String::from);
        assert_eq!(runner.calls.into_inner(), [("repo".into(), "symbol".into(), operands.into(), None)]);
        if available {
            assert!(matches!(result, Ok(crate::SymbolAnswer::Found(value)) if value.source == "fn check() {}"));
        } else {
            assert_eq!(result, Err(TingError::NotAvailable));
        }
    }
}
