use crate::answer::FileChange;
use edits::LinesChanged;
use files::FileChange as RecordChange;

/// A file an undo puts back, as an answer's file: its path relative to the repository with forward slashes, and its
/// hashes before and after. The undo restores whole files, so no characters are counted, no lines are named and
/// no line ending is given.
pub fn file_change_from_record(change: &RecordChange) -> FileChange {
    let parts: Vec<_> = change.path.iter().map(|part| part.to_string_lossy()).collect();
    FileChange {
        path: parts.join("/"),
        old_hash: change.old_hash.clone(),
        old_chars: 0,
        new_hash: change.new_hash.clone(),
        lines_changed: LinesChanged::default(),
        eol: None,
    }
}
