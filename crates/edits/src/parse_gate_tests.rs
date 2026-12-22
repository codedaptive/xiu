// codechi:test zut
use crate::parse_gate::parse_gate;
use crate::{FileRefusal, Outcome, RefusalCause};
use std::path::Path;
use ting::{FakeTing, ParseCheckAnswer, SyntaxError, TingError};

fn error(line: u32, col: u32, message: &str) -> SyntaxError {
    SyntaxError { line, col, message: message.to_string() }
}

fn refused(cause: RefusalCause, reason: &str) -> Result<Option<String>, FileRefusal> {
    Err(FileRefusal { cause, outcome: Outcome::Refused, reason: reason.to_string() })
}

fn note(reason: &str) -> Result<Option<String>, FileRefusal> {
    Ok(Some(reason.to_string()))
}

#[test]
fn parse_gate_accepts_dyn_ting() {
    let rows = [
        (ParseCheckAnswer::Parses, Ok(None)),
        (
            ParseCheckAnswer::Unsupported { reason: "unknown language".to_string() },
            note("the parse check was not run: unknown language"),
        ),
    ];
    for (answer, want) in rows {
        let fake = FakeTing { parse: Some(Ok(answer)), ..Default::default() };
        let dyn_ting: &dyn ting::Ting = &fake;
        assert_eq!(parse_gate(dyn_ting, Path::new("/repo"), "src/a.rs", b"fn a() {}\n"), want);
    }
}

#[test]
fn parse_gate_refuses_what_would_not_parse_and_notes_a_check_not_run() {
    let rows = [
        ("parses", true, Ok(ParseCheckAnswer::Parses), Ok(None)),
        ("first error, column as ting gives it", true,
         Ok(ParseCheckAnswer::Errors(vec![error(7, 2, "bad syntax"), error(9, 0, "later")])),
         refused(RefusalCause::ParseError, "src/a.rs would not parse: line 7, column 2 (column counted from 0 in UTF-16 units): bad syntax")),
        ("error at the first column", true, Ok(ParseCheckAnswer::Errors(vec![error(1, 0, "unexpected token")])),
         refused(RefusalCause::ParseError, "src/a.rs would not parse: line 1, column 0 (column counted from 0 in UTF-16 units): unexpected token")),
        ("errors, none listed", true, Ok(ParseCheckAnswer::Errors(Vec::new())), refused(RefusalCause::ParseError, "src/a.rs would not parse")),
        ("unsupported", true, Ok(ParseCheckAnswer::Unsupported { reason: "unknown language".to_string() }),
         note("the parse check was not run: unknown language")),
        ("ting does not answer part A", false, Ok(ParseCheckAnswer::Parses),
         note("the parse check was not run: Code Chi Ting does not answer part A")),
        ("ccting failed", true, Err(TingError::Failed { code: Some(1), stderr: "no index\n".to_string() }),
         note("the parse check was not run: ccting failed (exit 1): no index")),
        ("ccting gone", true, Err(TingError::NotAvailable),
         note("the parse check was not run: Code Chi Ting is not available")),
        ("unreadable", true, Err(TingError::Unreadable { detail: "not JSON".to_string() }),
         note("the parse check was not run: ccting's answer could not be read: not JSON")),
        ("answered from another folder's index", true, Err(TingError::OutsideRepo { index: "/up".to_string() }),
         refused(RefusalCause::OtherFolderIndex, "ccting answered from the index at /up, not this repository's; refused")),
    ];
    for (name, answers_a, check, want) in rows {
        let ting = FakeTing { unavailable: !answers_a, parse: answers_a.then_some(check), ..Default::default() };
        assert_eq!(parse_gate(&ting, Path::new("/repo"), "src/a.rs", b"fn a() {}\n"), want, "{name}");
    }
}
