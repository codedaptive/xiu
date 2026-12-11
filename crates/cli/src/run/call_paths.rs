use super::CheckedCall;
use std::path::Path;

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
            .map(|path| slash_joined(path))
            .collect(),
        CheckedCall::Batch(_) | CheckedCall::Unavailable => Vec::new(),
    }
}

fn slash_joined(path: &Path) -> String {
    path.iter().map(|part| part.to_string_lossy()).collect::<Vec<_>>().join("/")
}
