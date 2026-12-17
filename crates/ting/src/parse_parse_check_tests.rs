// codechi:test zit
use crate::parse_check_answer::ParseCheckAnswer;
use crate::parse_parse_check::parse_parse_check;
use crate::syntax_error::SyntaxError;
use crate::ting_error::TingError;

#[test]
fn parse_parse_check_rows() {
    // `None` expects `Unreadable`.
    let rows: [(&str, &str, Option<ParseCheckAnswer>); 7] = [
        ("parses", r#"{"parses":true}"#, Some(ParseCheckAnswer::Parses)),
        ("parses with unknown keys", r#"{"parses":true,"indexState":[],"staleFiles":[]}"#, Some(ParseCheckAnswer::Parses)),
        (
            "errors",
            r#"{"parses":false,"errors":[{"line":1,"col":0,"message":"expected `)`"},{"line":2,"col":4,"message":"unexpected end"}]}"#,
            Some(ParseCheckAnswer::Errors(vec![
                SyntaxError { line: 1, col: 0, message: "expected `)`".to_string() },
                SyntaxError { line: 2, col: 4, message: "unexpected end".to_string() },
            ])),
        ),
        ("errors key absent", r#"{"parses":false}"#, Some(ParseCheckAnswer::Errors(vec![]))),
        (
            "unsupported",
            r#"{"parses":false,"errors":[],"unsupported":"no parser for .xyz"}"#,
            Some(ParseCheckAnswer::Unsupported { reason: "no parser for .xyz".to_string() }),
        ),
        ("parses missing", r#"{"errors":[]}"#, None),
        ("malformed", r#"{"parses":"#, None),
    ];
    for (name, text, expected) in rows {
        match (parse_parse_check(text), expected) {
            (Ok(answer), Some(expected)) => assert_eq!(answer, expected, "row {name}"),
            (Err(TingError::Unreadable { .. }), None) => {}
            (other, expected) => panic!("row {name}: got {other:?}, expected {expected:?}"),
        }
    }
}
