use super::CheckedCall;
use crate::file_verbs::slashed_path;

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
        CheckedCall::Edit(_) | CheckedCall::Rename(_) | CheckedCall::Move(_) | CheckedCall::Inline(_)
        | CheckedCall::Delete(_)
        | CheckedCall::Batch(_) | CheckedCall::Unavailable => Vec::new(),
    }
}
