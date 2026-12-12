use crate::answer::{edit_refusal_answer, Answer};
use crate::args::Verb;
use crate::file_verbs::commit_planned;
use crate::kept::check_edit_target;
use edits::{EditSymbolRequest, TingClient};
use std::path::Path;

pub fn run_edit(
    request: &EditSymbolRequest,
    repo: &Path,
    walls: Option<&str>,
    kept: &[files::Kept],
    ting: &dyn TingClient,
) -> Answer {
    let plan = match edits::plan_edit_symbol_within(repo, walls, request, ting) {
        Ok(plan) => plan,
        Err(refusal) => return edit_refusal_answer(Verb::Edit, refusal),
    };
    if let Err(answer) = check_edit_target(Verb::Edit, repo, walls, kept, &plan.entry.path) {
        return *answer;
    }
    commit_planned(Verb::Edit, plan, request.dry_run, repo, walls, ting)
}
