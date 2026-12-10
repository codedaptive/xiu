use crate::answer::{file_answer, Answer, Outcome};
use crate::args::Verb;
use files::FilesError;
use std::path::{Path, MAIN_SEPARATOR};

/// The answer for a files-crate error: a hash mismatch is stale (exit 4), a disk failure failed (exit 5), and an
/// existing, missing or refused path refused (exit 1). The reason is the error's message with the repository root
/// removed wherever it appears, since the files crate names some paths joined to `repo`; the caller sees paths
/// relative to the repository.
pub fn files_error_answer(verb: Verb, repo: &Path, error: FilesError) -> Answer {
    let outcome = match error {
        FilesError::Stale { .. } => Outcome::Stale,
        FilesError::Disk { .. } => Outcome::Failed,
        FilesError::Exists { .. } | FilesError::Missing { .. } | FilesError::Refused { .. } => Outcome::Refused,
    };
    let root = format!("{}{MAIN_SEPARATOR}", repo.display());
    file_answer(verb, outcome, Vec::new(), Some(error.to_string().replace(&root, "")))
}
