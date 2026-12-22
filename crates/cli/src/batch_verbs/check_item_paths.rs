use super::{BatchItemRequest, CheckedItem, CheckedKind};
use crate::answer::{file_answer, files_error_answer, ting_unavailable, Answer, Outcome};
use crate::args::Verb;
use crate::file_verbs::slashed_path;
use crate::kept::{kept_overlap, kept_refusal};
use files::{leads_out_reason, normalise_repo_path, resolve_repo_parent_on, resolve_repo_path_on};
use std::path::{Path, PathBuf};
use ting::Part;

pub fn check_item_paths<'a>(
    disk: &dyn files::Disk,
    repo: &Path,
    walls: Option<&str>,
    kept: &[files::Kept],
    requests: &'a [BatchItemRequest],
    ting: &dyn ting::Ting,
) -> Result<Vec<CheckedItem<'a>>, Box<Answer>> {
    let mut checked = Vec::new();
    for (index, request) in requests.iter().enumerate() {
        let named = |mut answer: Box<Answer>| {
            answer.reason = answer.reason.take().map(|reason| format!("item {index}: {reason}"));
            answer
        };
        checked.push(check_item(disk, repo, walls, kept, request).map_err(named)?);
    }
    if checked.iter().any(|item| matches!(item.kind, CheckedKind::Edit(_))) && !ting.answers(Part::A) {
        return Err(Box::new(ting_unavailable(Verb::Batch)));
    }
    Ok(checked)
}

fn check_item<'a>(
    disk: &dyn files::Disk,
    repo: &Path,
    walls: Option<&str>,
    kept: &[files::Kept],
    request: &'a BatchItemRequest,
) -> Result<CheckedItem<'a>, Box<Answer>> {
    let refuse = |reason: String| Box::new(file_answer(Verb::Batch, Outcome::Refused, Vec::new(), Some(reason)));
    let source = |given: &str, resolved: Result<(String, PathBuf), String>, follow: bool| {
        let (relative, target) = resolved.map_err(refuse)?;
        check_side(disk, repo, walls, kept, given, &relative, follow)?;
        Ok::<_, Box<Answer>>((relative, target))
    };
    let ((path, target), kind) = match request {
        BatchItemRequest::Edit(request) => ((String::new(), PathBuf::new()), CheckedKind::Edit(request)),
        BatchItemRequest::EditFile(request) => {
            (source(&request.path, resolve_repo_path_on(disk, repo, &request.path), true)?, CheckedKind::EditFile(request))
        }
        BatchItemRequest::MoveFile { path, destination: given, expected_hash } => {
            let from = source(path, resolve_repo_parent_on(disk, repo, path), false)?;
            let destination = slashed_path(&normalise_repo_path(given).map_err(refuse)?);
            check_side(disk, repo, walls, kept, given, &destination, false)?;
            files::check_new_folders_on(disk, repo, walls, Path::new(&destination))
                .map_err(|error| files_refusal(given, error))?;
            (from, CheckedKind::Move { destination, expected_hash: expected_hash.as_ref() })
        }
        BatchItemRequest::DeleteFile { path, expected_hash } => {
            let from = source(path, resolve_repo_parent_on(disk, repo, path), false)?;
            (from, CheckedKind::Delete { expected_hash: expected_hash.as_ref() })
        }
    };
    Ok(CheckedItem { path, target, kind })
}

fn check_side(
    disk: &dyn files::Disk,
    repo: &Path,
    walls: Option<&str>,
    kept: &[files::Kept],
    given: &str,
    relative: &str,
    follow: bool,
) -> Result<(), Box<Answer>> {
    files::resolve_path_on(disk, repo, walls, Path::new(relative), follow).map_err(|error| files_refusal(given, error))?;
    match kept_overlap(disk, repo, &[given.to_string()], kept) {
        Some((record, path)) => Err(Box::new(kept_refusal(Verb::Batch, record, &path))),
        None => Ok(()),
    }
}

fn files_refusal(given: &str, error: files::FilesError) -> Box<Answer> {
    if error.is_outside_root() {
        return Box::new(file_answer(Verb::Batch, Outcome::Refused, Vec::new(), Some(leads_out_reason(given))));
    }
    Box::new(files_error_answer(Verb::Batch, error))
}
