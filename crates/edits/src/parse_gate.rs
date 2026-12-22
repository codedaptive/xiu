use crate::{FileRefusal, Outcome, RefusalCause, TingClient};
use std::path::Path;
use ting::{ParseCheckAnswer, Part, TingError};

pub fn parse_gate<T: TingClient + ?Sized>(
    ting: &T,
    repo: &Path,
    path: &str,
    bytes: &[u8],
) -> Result<Option<String>, FileRefusal> {
    if !ting.answers(Part::A) {
        return Ok(Some(not_run("Code Chi Ting does not answer part A")));
    }
    let answer = match ting.parse_check(repo, path, bytes) {
        Ok(answer) => answer,
        Err(error @ TingError::OutsideRepo { .. }) => {
            return Err(FileRefusal::caused(RefusalCause::OtherFolderIndex, Outcome::Refused, error.to_string()));
        }
        Err(error) => return Ok(Some(not_run(&error.to_string()))),
    };
    match answer {
        ParseCheckAnswer::Parses => Ok(None),
        ParseCheckAnswer::Unsupported { reason } => Ok(Some(not_run(&reason))),
        ParseCheckAnswer::Errors(errors) => {
            let reason = match errors.first() {
                Some(first) => format!(
                    "{path} would not parse: line {}, column {} (column counted from 0 in UTF-16 units): {}",
                    first.line, first.col, first.message
                ),
                None => format!("{path} would not parse"),
            };
            Err(FileRefusal::caused(RefusalCause::ParseError, Outcome::Refused, reason))
        }
    }
}

fn not_run(why: &str) -> String {
    format!("the parse check was not run: {why}")
}
