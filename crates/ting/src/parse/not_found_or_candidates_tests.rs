// codechi:test zut
use crate::parse::not_found_or_candidates;
use crate::symbol_place::SymbolPlace;
use crate::ting_error::TingError;

#[derive(Debug, PartialEq)]
enum Answer {
    NotFound(String),
    Ambiguous(Vec<SymbolPlace>),
}

#[test]
fn not_found_or_candidates_rows() {
    use Answer::{Ambiguous, NotFound};
    let rows = [
        (
            "not found before candidates",
            r#"{"not_found":"missing","candidates":[]}"#,
            Ok(Some(NotFound("missing".into()))),
        ),
        (
            "ambiguous",
            r#"{"candidates":[{"id":"a.rs::f","name":"f","kind":"function","file":"a.rs",
                "start_line":2,"end_line":3,"start_byte":8,"end_byte":20,"hash":"abc"}]}"#,
            Ok(Some(Ambiguous(vec![SymbolPlace {
                id: "a.rs::f".into(),
                name: "f".into(),
                kind: "function".into(),
                file: "a.rs".into(),
                start_line: 2,
                end_line: 3,
                start_byte: 8,
                end_byte: 20,
                hash: "abc".into(),
            }]))),
        ),
        ("candidate missing place", r#"{"candidates":[{"id":"x"}]}"#, Err(())),
        ("neither", r#"{"id":"x"}"#, Ok(None)),
        ("non-string not_found", r#"{"not_found":1}"#, Err(())),
    ];
    for (name, text, expected) in rows {
        match (not_found_or_candidates(text, NotFound, Ambiguous), expected) {
            (Ok(answer), Ok(expected)) => assert_eq!(answer, expected, "row {name}"),
            (Err(TingError::Unreadable { .. }), Err(())) => {}
            (other, expected) => panic!("row {name}: got {other:?}, expected {expected:?}"),
        }
    }
}
