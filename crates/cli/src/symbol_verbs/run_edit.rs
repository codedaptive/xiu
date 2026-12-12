use super::{check_edit_target, edit_refusal_answer};
use crate::answer::Answer;
use crate::args::Verb;
use crate::file_verbs::commit_planned;
use edits::{EditSymbolRequest, TingClient};
use std::path::Path;

pub fn run_edit(
    request: &EditSymbolRequest,
    repo: &Path,
    walls: Option<&str>,
    kept: &[files::Kept],
    ting: &dyn TingClient,
) -> Answer {
    let plan = match edits::plan_edit_symbol(repo, request, ting) {
        Ok(plan) => plan,
        Err(refusal) => return edit_refusal_answer(Verb::Edit, refusal),
    };
    if let Err(answer) = check_edit_target(Verb::Edit, repo, walls, kept, &plan.entry.path) {
        return *answer;
    }
    commit_planned(Verb::Edit, plan, request.dry_run, repo, walls, ting)
}
