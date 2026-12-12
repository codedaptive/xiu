use super::edit_refusal_answer;
use crate::answer::{file_answer, files_error_answer, Answer, Outcome};
use crate::args::Verb;
use crate::file_verbs::{commit_planned, leads_out_reason};
use crate::kept::{kept_overlap, kept_refusal};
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
    let path = &plan.entry.path;
    if let Err(error) = files::check_target(repo, walls, Path::new(path), files::TargetOp::Write) {
        if error.is_outside_root() {
            return file_answer(Verb::Edit, Outcome::Refused, Vec::new(), Some(leads_out_reason(path)));
        }
        return files_error_answer(Verb::Edit, error);
    }
    if let Some((record, overlap)) = kept_overlap(repo, std::slice::from_ref(path), kept) {
        return kept_refusal(Verb::Edit, record, &overlap);
    }
    commit_planned(Verb::Edit, plan, request.dry_run, repo, walls, ting)
}
