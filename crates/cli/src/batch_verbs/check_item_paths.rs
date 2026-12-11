use super::{resolve_destination, BatchItemRequest, CheckedItem, CheckedKind};
use crate::answer::{file_answer, ting_unavailable, Answer, Outcome};
use crate::args::Verb;
use crate::file_verbs::{resolve_repo_parent, resolve_repo_path};
use std::path::Path;

/// Checks the paths of every batch item in the repository `repo`, in order, before any batch record is read: an
/// `edit_file` path through `resolve_repo_path`, a move's source and a delete's path through `resolve_repo_parent`
/// (the files crate moves or deletes a link at the path as itself, never its target, so only the link's own location
/// is checked, and a dangling link or one leading out of the repository is moved or deleted like any other), and a
/// move's destination through `resolve_destination`. The first refusal is the batch's answer, its reason naming the
/// item (`item <n>: `, 0-based). An `edit` item answers unavailable: `read_batch_items` let it through only because
/// Ting does not answer part A.
pub fn check_item_paths<'a>(
    repo: &Path,
    requests: &'a [BatchItemRequest],
) -> Result<Vec<CheckedItem<'a>>, Box<Answer>> {
    requests.iter().enumerate().map(|(index, request)| check_item(repo, index, request)).collect()
}

fn check_item<'a>(repo: &Path, index: usize, request: &'a BatchItemRequest) -> Result<CheckedItem<'a>, Box<Answer>> {
    let refuse = |reason: String| {
        Box::new(file_answer(Verb::Batch, Outcome::Refused, Vec::new(), Some(format!("item {index}: {reason}"))))
    };
    let (path, kind, resolve): (_, _, fn(&Path, &str) -> Result<_, String>) = match request {
        BatchItemRequest::Edit => return Err(Box::new(ting_unavailable(Verb::Batch))),
        BatchItemRequest::EditFile(request) => (&request.path, CheckedKind::EditFile(request), resolve_repo_path),
        BatchItemRequest::MoveFile { path, destination, expected_hash } => {
            let destination = resolve_destination(repo, destination).map_err(refuse)?;
            (path, CheckedKind::Move { destination, expected_hash: expected_hash.as_ref() }, resolve_repo_parent)
        }
        BatchItemRequest::DeleteFile { path, expected_hash } => {
            (path, CheckedKind::Delete { expected_hash: expected_hash.as_ref() }, resolve_repo_parent)
        }
    };
    let (path, target) = resolve(repo, path).map_err(refuse)?;
    Ok(CheckedItem { path, target, kind })
}
