use crate::answer::{file_answer, file_change_from_entry, Answer, Outcome};
use crate::args::Verb;
use crate::batch_verbs::files_error_answer;
use edits::{PlannedWrite, TingClient};
use std::path::Path;

/// Answers a planned change: on a dry run `planned` with the plan's note, else written to `target` whole by
/// `edits::apply`, which then tells Ting of the change, with the note it gives. When Ting was not told, the next
/// step says how to catch it up. A files-crate error answers through `files_error_answer`: an existing, missing or
/// refused path is refused (exit 1), a hash mismatch stale (exit 4), a disk failure failed (exit 5).
pub fn commit_planned(
    verb: Verb,
    plan: PlannedWrite,
    dry_run: bool,
    repo: &Path,
    target: &Path,
    ting: &dyn TingClient,
) -> Answer {
    if dry_run {
        let file = file_change_from_entry(plan.entry, plan.old_chars);
        return file_answer(verb, Outcome::Planned, vec![file], plan.note);
    }
    match edits::apply(repo, target, &plan, ting) {
        Ok(applied) => {
            let path = plan.entry.path.clone();
            let file = file_change_from_entry(plan.entry, plan.old_chars);
            let mut answer = file_answer(verb, Outcome::Written, vec![file], applied.note);
            if !applied.ting_told {
                answer.next =
                    format!("run ccting changed {path} once Code Chi Ting answers, or let its watcher catch up");
            }
            answer
        }
        Err(error) => files_error_answer(verb, error),
    }
}
