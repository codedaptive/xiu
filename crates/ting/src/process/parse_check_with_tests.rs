// codechi:test zut
use super::stand_in_runner::StandInRunner;
use crate::process::parse_check_with;
use crate::TingError;
use std::path::Path;

#[test]
fn parse_check_with_rows() {
    let rows = [
        (Ok("reply".to_string()), Some("reply"), Ok("parsed reply".to_string())),
        (Err(TingError::NotAvailable), None, Err(TingError::NotAvailable)),
    ];
    for (answer, input, expected) in rows {
        let runner = StandInRunner { answer, calls: Default::default() };
        let mut received = None;
        let result = parse_check_with(&runner, Path::new("repo"), "a.rs", b"fn f(", |text| {
            received = Some(text.to_string());
            Ok(format!("parsed {text}"))
        });
        let operands = ["a.rs"].map(String::from);
        assert_eq!(runner.calls.into_inner(), [("repo".into(), "parse-check".into(), operands.into(), Some(b"fn f(".to_vec()))]);
        assert_eq!(received.as_deref(), input);
        assert_eq!(result, expected);
    }
}
