use crate::answer::FileChange;
use edits::LinesChanged;
use files::FileChange as RecordChange;

pub fn file_change_from_record(change: &RecordChange) -> FileChange {
    FileChange {
        path: crate::file_verbs::slashed_path(&change.path),
        old_hash: change.old_hash.clone(),
        old_chars: 0,
        new_hash: change.new_hash.clone(),
        lines_changed: LinesChanged::default(),
        eol: None,
    }
}
