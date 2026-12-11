use crate::answer::{file_answer, Answer, Outcome};
use crate::args::Verb;
use files::FilesError;

/// The answer for a files-crate error: a hash mismatch is stale (exit 4), a disk failure failed (exit 5), and an
/// existing, missing or refused path refused (exit 1). A batch move's or delete's missing source arrives here as
/// Missing (refused) when the item gives no `expected_hash`, and as Stale (stale) when it gives one: the batch caller's
/// `missing_as_stale` turns that Missing into Stale first. The reason is the error's message; a walls refusal from
/// `write` or `edit-file` names the absolute target.
pub fn files_error_answer(verb: Verb, error: FilesError) -> Answer {
    let outcome = match error {
        FilesError::Stale { .. } => Outcome::Stale,
        FilesError::Disk { .. } => Outcome::Failed,
        FilesError::Exists { .. } | FilesError::Missing { .. } | FilesError::Refused { .. } => Outcome::Refused,
    };
    file_answer(verb, outcome, Vec::new(), Some(error.to_string()))
}
