use crate::answer::{file_answer, file_change_from_entry, files_error_answer, ting_catch_up, Answer, Outcome};
use crate::args::Verb;
use edits::PlannedWrite;
use std::path::Path;

pub fn commit_planned(
    disk: &dyn files::Disk,
    verb: Verb,
    plan: PlannedWrite,
    dry_run: bool,
    repo: &Path,
    walls: Option<&str>,
    ting: &dyn ting::Ting,
) -> Answer {
    let parse_checked = plan.note.is_none();
    if dry_run {
        let file = file_change_from_entry(plan.entry, plan.old_chars);
        return Answer { parse_checked, ..file_answer(verb, Outcome::Planned, vec![file], plan.note) };
    }
    match edits::apply_within_on(disk, repo, walls, Path::new(&plan.entry.path), &plan, ting) {
        Ok(applied) => {
            let path = plan.entry.path.clone();
            let file = file_change_from_entry(plan.entry, plan.old_chars);
            let mut answer = file_answer(verb, Outcome::Written, vec![file], applied.note);
            answer.parse_checked = parse_checked;
            answer.ting_told = applied.ting_told;
            if !applied.ting_told {
                answer.next = ting_catch_up(&[path]);
            }
            answer
        }
        Err(error) => files_error_answer(verb, error),
    }
}
