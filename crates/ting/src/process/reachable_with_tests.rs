// codechi:test zut
use super::stand_in_runner::StandInRunner;
use crate::process::reachable_with;
use crate::TingError;
use std::path::Path;

#[test]
fn reachable_with_rows() {
    let rows = [
        (Ok("reply".to_string()), Some("reply"), Ok("parsed reply".to_string())),
        (Err(TingError::NotAvailable), None, Err(TingError::NotAvailable)),
    ];
    for (answer, input, expected) in rows {
        let runner = StandInRunner { answer, calls: Default::default() };
        let mut received = None;
        let result = reachable_with(&runner, Path::new("repo"), "helper", |text| {
            received = Some(text.to_string());
            Ok(format!("parsed {text}"))
        });
        let operands = ["helper"].map(String::from);
        assert_eq!(runner.calls.into_inner(), [("repo".into(), "reachable".into(), operands.into(), None)]);
        assert_eq!(received.as_deref(), input);
        assert_eq!(result, expected);
    }
}
