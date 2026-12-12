use super::{commit_planned, resolve_verb_target};
use crate::answer::{file_answer, Answer, Outcome};
use crate::args::Verb;
use edits::{plan_edit_file, EditFileRequest, TingClient};
use files::TargetOp;
use std::path::Path;

pub fn run_edit_file(request: &EditFileRequest, repo: &Path, walls: Option<&str>, ting: &dyn TingClient) -> Answer {
    let path = match resolve_verb_target(Verb::EditFile, repo, walls, &request.path, TargetOp::Write) {
        Ok(resolved) => resolved,
        Err(answer) => return *answer,
    };
    let current = match files::read_current_at(repo, Path::new(&path)) {
        Ok(current) => current,
        Err(error) => return file_answer(Verb::EditFile, Outcome::Failed, Vec::new(), Some(error.to_string())),
    };
    match plan_edit_file(repo, &path, request, current.as_deref(), ting) {
        Ok(plan) => commit_planned(Verb::EditFile, plan, request.dry_run, repo, walls, ting),
        Err(refusal) => file_answer(Verb::EditFile, refusal.outcome.into(), Vec::new(), Some(refusal.reason)),
    }
}
