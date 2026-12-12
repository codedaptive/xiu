use crate::answer::{file_answer, Answer, Outcome};
use crate::args::Verb;
use edits::TingClient;
use std::path::Path;
use ting::{ParseCheckAnswer, Part, TingError};

pub fn parse_note(
    verb: Verb, ting: &dyn TingClient, repo: &Path, path: &str, bytes: &[u8],
) -> Result<Option<String>, Box<Answer>> {
    let skipped = |why: &str| Ok(Some(format!("the parse check was not run: {why}")));
    if !ting.answers(Part::A) {
        return skipped("Code Chi Ting does not answer part A");
    }
    let reason = match ting.parse_check(repo, path, bytes) {
        Ok(ParseCheckAnswer::Parses) => return Ok(None),
        Ok(ParseCheckAnswer::Unsupported { reason }) => return skipped(&reason),
        Err(error @ TingError::OutsideRepo { .. }) => error.to_string(),
        Err(error) => return skipped(&error.to_string()),
        Ok(ParseCheckAnswer::Errors(errors)) => match errors.first() {
            Some(first) => format!(
                "{path} would not parse: line {}, column {} (column counted from 0 in UTF-16 units): {}",
                first.line, first.col, first.message
            ),
            None => format!("{path} would not parse"),
        },
    };
    Err(Box::new(file_answer(verb, Outcome::Refused, vec![], Some(reason))))
}
