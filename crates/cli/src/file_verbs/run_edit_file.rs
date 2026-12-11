use super::{commit_planned, named_as, resolve_verb_target};
use crate::answer::{file_answer, Answer, Outcome};
use crate::args::Verb;
use edits::{plan_edit_file, EditFileRequest, TingClient};
use files::{read_current, TargetOp};
use std::path::Path;

pub fn run_edit_file(request: &EditFileRequest, repo: &Path, walls: Option<&str>, ting: &dyn TingClient) -> Answer {
    let (path, target) = match resolve_verb_target(Verb::EditFile, repo, walls, &request.path, TargetOp::Write) {
        Ok(resolved) => resolved,
        Err(answer) => return *answer,
    };
    let current = match read_current(&target) {
        Ok(current) => current,
        Err(error) => {
            return file_answer(
                Verb::EditFile,
                Outcome::Failed,
                Vec::new(),
                Some(named_as(error, &target, &path).to_string()),
            );
        }
    };
    match plan_edit_file(repo, &path, request, current.as_deref(), ting) {
        Ok(plan) => commit_planned(Verb::EditFile, plan, request.dry_run, repo, walls, &target, ting),
        Err(refusal) => file_answer(Verb::EditFile, refusal.outcome.into(), Vec::new(), Some(refusal.reason)),
    }
}
