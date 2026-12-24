use crate::answer::{edit_refusal_answer, symbol_edit_refusal_answer, Answer};
use crate::args::Verb;
use crate::file_verbs::commit_planned;
use crate::kept::check_edit_target;
use edits::EditSymbolRequest;
use std::path::Path;

pub fn run_edit(
    disk: &dyn files::Disk,
    request: &EditSymbolRequest,
    repo: &Path,
    walls: Option<&str>,
    kept: &[files::Kept],
    ting: &dyn ting::Ting,
) -> Answer {
    let resolved = match edits::resolve_edit_symbol(repo, request, ting) {
        Ok(resolved) => resolved,
        Err(refusal) => return symbol_edit_refusal_answer(Verb::Edit, &request.symbol, refusal),
    };
    if let Err(answer) = check_edit_target(disk, Verb::Edit, repo, walls, kept, resolved.path()) {
        return *answer;
    }
    match edits::plan_resolved_edit_symbol_on(disk, repo, walls, request, &resolved, ting) {
        Ok(plan) => commit_planned(disk, Verb::Edit, plan, request.dry_run, repo, walls, ting),
        Err(refusal) => edit_refusal_answer(Verb::Edit, refusal),
    }
}
