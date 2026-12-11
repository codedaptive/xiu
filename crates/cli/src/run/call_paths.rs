use super::CheckedCall;
use crate::file_verbs::slashed_path;

/// The paths a checked command works on, as text in the order given: write and edit-file name the request's path;
/// undo names each file its planned record changes and each move's destination, from `undo`, joined with `/`. A batch
/// names none, since `check_item_paths` checks each item's paths in item order, and a command answered `unavailable`
/// names none.
pub fn call_paths(checked: &CheckedCall, undo: Option<&files::BatchOutcome>) -> Vec<String> {
    match checked {
        CheckedCall::EditFile(request) => vec![request.path.clone()],
        CheckedCall::Write(request) => vec![request.path.clone()],
        CheckedCall::Undo => undo
            .into_iter()
            .flat_map(|outcome| &outcome.files)
            .flat_map(|file| std::iter::once(&file.path).chain(&file.destination))
            .map(|path| slashed_path(path))
            .collect(),
        CheckedCall::Batch(_) | CheckedCall::Unavailable => Vec::new(),
    }
}
