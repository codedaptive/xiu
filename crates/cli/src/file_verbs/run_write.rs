use super::{commit_planned, resolve_verb_target};
use crate::answer::{edit_refusal_answer, file_answer, Answer, Outcome};
use crate::args::Verb;
use edits::{plan_write, BaseHash, WriteRequest};
use files::TargetOp;
use std::path::Path;

pub fn run_write(
    disk: &dyn files::Disk,
    request: &WriteRequest,
    repo: &Path,
    walls: Option<&str>,
    ting: &dyn ting::Ting,
) -> Answer {
    let op = match request.base_hash {
        Some(BaseHash::Absent) => TargetOp::Create,
        _ => TargetOp::Write,
    };
    let path = match resolve_verb_target(disk, Verb::Write, repo, walls, &request.path, op) {
        Ok(resolved) => resolved,
        Err(answer) => return *answer,
    };
    let current = match files::read_current_at(repo, Path::new(&path)) {
        Ok(current) => current,
        Err(error) => return file_answer(Verb::Write, Outcome::Failed, Vec::new(), Some(error.to_string())),
    };
    match plan_write(repo, &path, request, current.as_deref(), ting) {
        Ok(plan) => commit_planned(disk, Verb::Write, plan, request.dry_run, repo, walls, ting),
        Err(refusal) => edit_refusal_answer(Verb::Write, refusal.into()),
    }
}
