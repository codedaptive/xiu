// codechi:test zut
use super::stand_in_runner::StandInRunner;
use crate::typed_calls_with::symbols_in_with;
use crate::TingError;
use std::path::Path;

#[test]
fn symbols_in_with_rows() {
    let text = r#"{"file":"src/lib.rs","hash":"abc","symbols":[]}"#;
    let rows = [(Ok(text.to_string()), true), (Err(TingError::NotAvailable), false)];
    for (answer, available) in rows {
        let runner = StandInRunner { answer, calls: Default::default() };
        let result = symbols_in_with(&runner, Path::new("repo"), "src/lib.rs");
        let operands = ["src/lib.rs"].map(String::from);
        assert_eq!(runner.calls.into_inner(), [("repo".into(), "symbols-in".into(), operands.into(), None)]);
        if available {
            assert!(matches!(result, Ok(crate::SymbolsInAnswer::Found(value)) if value.hash == "abc"));
        } else {
            assert_eq!(result, Err(TingError::NotAvailable));
        }
    }
}
