use super::{commit_planned, request_json, resolve_repo_path};
use crate::answer::{file_answer, Answer, Outcome};
use crate::args::{UsageError, VerbCall};
use edits::{plan_edit_file, EditFileRequest, TingClient};
use files::read_current;
use std::path::Path;

/// `edit-file` in the repository `repo`: reads the request (one the edits crate will not read, such as base_hash
/// `absent`, is a usage error), resolves the path, reads the file, has the edits crate plan the edit (its parse
/// check through `ting` included) and commits it.
pub fn run_edit_file(call: &VerbCall, repo: &Path, ting: &dyn TingClient) -> Result<Answer, UsageError> {
    let request: EditFileRequest =
        serde_json::from_value(request_json(call)).map_err(|error| UsageError { message: error.to_string() })?;
    let (path, target) = match resolve_repo_path(repo, &request.path) {
        Ok(resolved) => resolved,
        Err(reason) => return Ok(file_answer(call.verb, Outcome::Refused, Vec::new(), Some(reason))),
    };
    let current = match read_current(&target) {
        Ok(current) => current,
        Err(error) => return Ok(file_answer(call.verb, Outcome::Failed, Vec::new(), Some(error.to_string()))),
    };
    Ok(match plan_edit_file(repo, &path, &request, current.as_deref(), ting) {
        Ok(plan) => commit_planned(call.verb, plan, request.dry_run, repo, &target, ting),
        Err(refusal) => file_answer(call.verb, refusal.outcome.into(), Vec::new(), Some(refusal.reason)),
    })
}
