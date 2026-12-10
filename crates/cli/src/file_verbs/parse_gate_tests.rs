use super::{parse_gate, Refusal, TingClient};
use edits::Outcome;
use std::path::Path;
use ting::{ParseCheckAnswer, Part, SyntaxError, TingError};

/// A Ting that answers part A or not, and gives one parse-check answer.
struct FakeTing {
    answers_a: bool,
    check: Result<ParseCheckAnswer, TingError>,
}

impl TingClient for FakeTing {
    fn answers(&self, part: Part) -> bool {
        self.answers_a && part == Part::A
    }

    fn parse_check(&self, _repo: &Path, _path: &str, _content: &[u8]) -> Result<ParseCheckAnswer, TingError> {
        self.check.clone()
    }
}

fn error(line: u32, col: u32, message: &str) -> SyntaxError {
    SyntaxError { line, col, message: message.to_string() }
}

fn refused(reason: &str) -> Result<Option<String>, Refusal> {
    Err(Refusal { outcome: Outcome::Refused, reason: reason.to_string() })
}

fn note(reason: &str) -> Result<Option<String>, Refusal> {
    Ok(Some(reason.to_string()))
}

#[test]
fn parse_gate_refuses_what_would_not_parse_and_notes_a_check_not_run() {
    let rows = [
        ("parses", true, Ok(ParseCheckAnswer::Parses), Ok(None)),
        ("first error, column 1-based", true,
         Ok(ParseCheckAnswer::Errors(vec![error(7, 2, "bad syntax"), error(9, 0, "later")])),
         refused("src/a.rs would not parse: line 7, column 3: bad syntax")),
        ("error at the first column", true, Ok(ParseCheckAnswer::Errors(vec![error(1, 0, "unexpected token")])),
         refused("src/a.rs would not parse: line 1, column 1: unexpected token")),
        ("errors, none listed", true, Ok(ParseCheckAnswer::Errors(Vec::new())), refused("src/a.rs would not parse")),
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
         refused("ccting answered from the index at /up, not this repository's; refused")),
    ];
    for (name, answers_a, check, want) in rows {
        let ting = FakeTing { answers_a, check };
        assert_eq!(parse_gate(&ting, Path::new("/repo"), "src/a.rs", b"fn a() {}\n"), want, "{name}");
    }
}
