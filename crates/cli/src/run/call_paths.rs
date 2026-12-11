use super::CheckedCall;
use crate::batch_verbs::BatchItemRequest;
use std::path::Path;

/// The paths a checked command works on, as text in the order given: write and edit-file name the request's path;
/// a batch names each item's path and a move's destination (a symbol `edit` item names none); undo names each file
/// its planned record changes and each move's destination, from `undo`, joined with `/`; a command answered
/// `unavailable` names none.
pub fn call_paths(checked: &CheckedCall, undo: Option<&files::BatchOutcome>) -> Vec<String> {
    match checked {
        CheckedCall::EditFile(request) => vec![request.path.clone()],
        CheckedCall::Write(request) => vec![request.path.clone()],
        CheckedCall::Batch(items) => items.iter().flat_map(item_paths).collect(),
        CheckedCall::Undo => undo
            .into_iter()
            .flat_map(|outcome| &outcome.files)
            .flat_map(|file| std::iter::once(&file.path).chain(&file.destination))
            .map(|path| slash_joined(path))
            .collect(),
        CheckedCall::Unavailable => Vec::new(),
    }
}

fn item_paths(item: &BatchItemRequest) -> Vec<String> {
    match item {
        BatchItemRequest::Edit => Vec::new(),
        BatchItemRequest::EditFile(request) => vec![request.path.clone()],
        BatchItemRequest::MoveFile { path, destination, .. } => vec![path.clone(), destination.clone()],
        BatchItemRequest::DeleteFile { path, .. } => vec![path.clone()],
    }
}

fn slash_joined(path: &Path) -> String {
    path.iter().map(|part| part.to_string_lossy()).collect::<Vec<_>>().join("/")
}
