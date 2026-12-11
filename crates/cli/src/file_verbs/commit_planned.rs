use super::named_as;
use crate::answer::{file_answer, file_change_from_entry, files_error_answer, ting_catch_up, Answer, Outcome};
use crate::args::Verb;
use edits::{PlannedWrite, TingClient};
use std::path::Path;

pub fn commit_planned(
    verb: Verb,
    plan: PlannedWrite,
    dry_run: bool,
    repo: &Path,
    walls: Option<&str>,
    target: &Path,
    ting: &dyn TingClient,
) -> Answer {
    if dry_run {
        let file = file_change_from_entry(plan.entry, plan.old_chars);
        return file_answer(verb, Outcome::Planned, vec![file], plan.note);
    }
    match edits::apply_within(repo, walls, target, &plan, ting) {
        Ok(applied) => {
            let path = plan.entry.path.clone();
            let file = file_change_from_entry(plan.entry, plan.old_chars);
            let mut answer = file_answer(verb, Outcome::Written, vec![file], applied.note);
            if !applied.ting_told {
                answer.next = ting_catch_up(&[path]);
            }
            answer
        }
        Err(error) => files_error_answer(verb, named_as(error, target, &plan.entry.path)),
    }
}
