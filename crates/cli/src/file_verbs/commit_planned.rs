use super::{parse_gate, PlannedWrite, TingClient};
use crate::answer::{file_answer, file_change_from_entry, Answer, Outcome};
use crate::args::Verb;
use files::FilesError;
use std::path::Path;

/// Puts a planned change through the parse check, then writes it to `target` whole (not on a dry run, which
/// answers `planned` as the real run would). A file that would not parse is refused; a file `create` finds
/// already there is refused; any other disk failure is `failed` (exit 5). A parse check that was not run is said
/// in the answer's `reason`.
pub fn commit_planned(
    verb: Verb,
    plan: PlannedWrite,
    dry_run: bool,
    repo: &Path,
    target: &Path,
    ting: &dyn TingClient,
) -> Answer {
    let note = match parse_gate(ting, repo, &plan.entry.path, &plan.bytes) {
        Ok(note) => note,
        Err(refusal) => return file_answer(verb, refusal.outcome.into(), Vec::new(), Some(refusal.reason)),
    };
    let file = file_change_from_entry(plan.entry, plan.old_chars);
    if dry_run {
        return file_answer(verb, Outcome::Planned, vec![file], note);
    }
    let written = if plan.create {
        files::create_atomic(target, &plan.bytes)
    } else {
        files::write_atomic(target, &plan.bytes)
    };
    match written {
        Ok(()) => file_answer(verb, Outcome::Written, vec![file], note),
        Err(error @ FilesError::Exists { .. }) => {
            file_answer(verb, Outcome::Refused, Vec::new(), Some(error.to_string()))
        }
        Err(error) => file_answer(verb, Outcome::Failed, Vec::new(), Some(error.to_string())),
    }
}
