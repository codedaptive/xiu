use super::{commit_planned, resolve_verb_target};
use crate::answer::{edit_refusal_answer, files_error_answer, Answer};
use crate::args::Verb;
use edits::{plan_edit_file, EditFileRequest};
use files::TargetOp;
use std::path::Path;

pub fn run_edit_file(
    disk: &dyn files::Disk,
    request: &EditFileRequest,
    repo: &Path,
    walls: Option<&str>,
    ting: &dyn ting::Ting,
) -> Answer {
    let path = match resolve_verb_target(disk, Verb::EditFile, repo, walls, &request.path, TargetOp::Write) {
        Ok(resolved) => resolved,
        Err(answer) => return *answer,
    };
    let current = match files::read_current_at_on(disk, repo, Path::new(&path)) {
        Ok(current) => current,
        Err(error) => return files_error_answer(Verb::EditFile, error),
    };
    match plan_edit_file(repo, &path, request, current.as_deref(), ting) {
        Ok(plan) => commit_planned(disk, Verb::EditFile, plan, request.dry_run, repo, walls, ting),
        Err(refusal) => edit_refusal_answer(Verb::EditFile, refusal.into()),
    }
}
