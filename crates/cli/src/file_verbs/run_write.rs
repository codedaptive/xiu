use super::{commit_planned, named_as, resolve_verb_target};
use crate::answer::{file_answer, Answer, Outcome};
use crate::args::Verb;
use edits::{plan_write, BaseHash, TingClient, WriteRequest};
use files::{read_current, TargetOp};
use std::path::Path;

pub fn run_write(request: &WriteRequest, repo: &Path, walls: Option<&str>, ting: &dyn TingClient) -> Answer {
    let op = match request.base_hash {
        Some(BaseHash::Absent) => TargetOp::Create,
        _ => TargetOp::Write,
    };
    let (path, target) = match resolve_verb_target(Verb::Write, repo, walls, &request.path, op) {
        Ok(resolved) => resolved,
        Err(answer) => return *answer,
    };
    let current = match read_current(&target) {
        Ok(current) => current,
        Err(error) => {
            return file_answer(
                Verb::Write,
                Outcome::Failed,
                Vec::new(),
                Some(named_as(error, &target, &path).to_string()),
            );
        }
    };
    match plan_write(repo, &path, request, current.as_deref(), ting) {
        Ok(plan) => commit_planned(Verb::Write, plan, request.dry_run, repo, walls, &target, ting),
        Err(refusal) => file_answer(Verb::Write, refusal.outcome.into(), Vec::new(), Some(refusal.reason)),
    }
}
