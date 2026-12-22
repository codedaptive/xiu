// codechi:test rit
use super::{parse_note, FakeTing};
use crate::{Outcome, Verb};
use std::path::Path;
use ting::{ParseCheckAnswer, SyntaxError, TingError};

#[test]
fn parse_check_skips_or_refuses() {
    let error = SyntaxError { line: 4, col: 0, message: "bad".into() };
    for (parse, refused, token) in [
        (Ok(ParseCheckAnswer::Parses), false, None),
        (Ok(ParseCheckAnswer::Unsupported { reason: "unknown".into() }), false, Some("unknown")),
        (Err(TingError::NotAvailable), false, Some("not run")),
        (Ok(ParseCheckAnswer::Errors(vec![error])), true, Some("line 4, column 0")),
        (Err(TingError::OutsideRepo { index: "other".into() }), true, Some("other")),
    ] {
        let ting = FakeTing { parse: Some(parse), ..FakeTing::default() };
        let result = parse_note(Verb::Rename, &ting, Path::new("."), "a", b"new");
        assert_eq!(result.is_err(), refused);
        let note = result.unwrap_or_else(|answer| {
            assert_eq!(answer.outcome, Outcome::Refused);
            answer.reason
        });
        assert_eq!(note.is_some(), token.is_some());
        if let Some(word) = token { assert!(note.unwrap().contains(word)); }
    }
}
