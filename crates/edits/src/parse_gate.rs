use crate::{FileRefusal, Outcome, TingClient};
use std::path::Path;
use ting::{ParseCheckAnswer, Part, TingError};

/// The parse check that sits before every write of a one-file change, dry runs included. `Ok(None)`: the new bytes
/// parse. `Ok(Some(note))`: the check was not run (Ting does not answer part A, has no parser for the file, or
/// gave no answer), so the write goes ahead and the note says why. `Err`: the bytes would not parse, refused with
/// the first error's line and column as Ting gives them (line 1-based, column counted from 0 in UTF-16 units); or
/// ccting answered from another folder's index, which ting's contract refuses so no write follows it.
pub(crate) fn parse_gate(
    ting: &dyn TingClient,
    repo: &Path,
    path: &str,
    bytes: &[u8],
) -> Result<Option<String>, FileRefusal> {
    if !ting.answers(Part::A) {
        return Ok(Some(not_run("Code Chi Ting does not answer part A")));
    }
    // Any other error counts as not run: the installed ccting exits 1 on a repository it has not indexed.
    let answer = match ting.parse_check(repo, path, bytes) {
        Ok(answer) => answer,
        Err(error @ TingError::OutsideRepo { .. }) => {
            return Err(FileRefusal { outcome: Outcome::Refused, reason: error.to_string() })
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
            Err(FileRefusal { outcome: Outcome::Refused, reason })
        }
    }
}

fn not_run(why: &str) -> String {
    format!("the parse check was not run: {why}")
}
