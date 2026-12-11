use super::{commit_planned, resolve_repo_path};
use crate::answer::{file_answer, Answer, Outcome};
use crate::args::Verb;
use edits::{plan_write, TingClient, WriteRequest};
use files::read_current;
use std::path::Path;

/// `write` in the repository `repo`, on a request already read (`check_call`): resolves the path, reads the file,
/// has the edits crate plan the write (its parse check through `ting` included) and commits it inside the zone
/// `walls`.
pub fn run_write(request: &WriteRequest, repo: &Path, walls: Option<&str>, ting: &dyn TingClient) -> Answer {
    let (path, target) = match resolve_repo_path(repo, &request.path) {
        Ok(resolved) => resolved,
        Err(reason) => return file_answer(Verb::Write, Outcome::Refused, Vec::new(), Some(reason)),
    };
    let current = match read_current(&target) {
        Ok(current) => current,
        Err(error) => return file_answer(Verb::Write, Outcome::Failed, Vec::new(), Some(error.to_string())),
    };
    match plan_write(repo, &path, request, current.as_deref(), ting) {
        Ok(plan) => commit_planned(Verb::Write, plan, request.dry_run, repo, walls, &target, ting),
        Err(refusal) => file_answer(Verb::Write, refusal.outcome.into(), Vec::new(), Some(refusal.reason)),
    }
}
