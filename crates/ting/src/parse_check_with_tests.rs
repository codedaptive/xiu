// codechi:test zut
use super::stand_in_runner::StandInRunner;
use crate::typed_calls_with::parse_check_with;
use crate::TingError;
use std::path::Path;

#[test]
fn parse_check_with_rows() {
    let text = r#"{"parses":false,"errors":[{"line":1,"col":0,"message":"expected `)`"},{"line":2,"col":4,"message":"unexpected end"}]}"#;
    let rows = [(Ok(text.to_string()), true), (Err(TingError::NotAvailable), false)];
    for (answer, available) in rows {
        let runner = StandInRunner { answer, calls: Default::default() };
        let result = parse_check_with(&runner, Path::new("repo"), "a.rs", b"fn f(");
        let operands = ["a.rs"].map(String::from);
        assert_eq!(runner.calls.into_inner(), [("repo".into(), "parse-check".into(), operands.into(), Some(b"fn f(".to_vec()))]);
        if available {
            assert!(matches!(result, Ok(crate::ParseCheckAnswer::Errors(errors)) if errors[1].col == 4));
        } else {
            assert_eq!(result, Err(TingError::NotAvailable));
        }
    }
}
