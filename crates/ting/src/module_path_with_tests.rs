// codechi:test zut
use super::stand_in_runner::StandInRunner;
use crate::typed_calls_with::module_path_with;
use crate::TingError;
use std::path::Path;

#[test]
fn module_path_with_rows() {
    let text = r#"{"file":"src/lib.rs","hash":"abc","language":"rust","module_path":"crate","crate":"fixture","parent":null,"indexState":[]}"#;
    let rows = [(Ok(text.to_string()), true), (Err(TingError::NotAvailable), false)];
    for (answer, available) in rows {
        let runner = StandInRunner { answer, calls: Default::default() };
        let result = module_path_with(&runner, Path::new("repo"), "src/lib.rs", "rust");
        let operands = ["src/lib.rs", "rust"].map(String::from);
        assert_eq!(runner.calls.into_inner(), [("repo".into(), "module-path".into(), operands.into(), None)]);
        if available {
            assert!(matches!(result, Ok(crate::ModulePathAnswer::Found(value)) if value.module_path.as_deref() == Some("crate")));
        } else {
            assert_eq!(result, Err(TingError::NotAvailable));
        }
    }
}
