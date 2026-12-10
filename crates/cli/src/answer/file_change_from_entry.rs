use super::FileChange;
use edits::FileEntry;

/// The edits crate's file entry as an answer's file: every field carried over, the line ending always known, and
/// `old_chars` (the file's characters before the change, which the entry does not hold) as given.
pub fn file_change_from_entry(entry: FileEntry, old_chars: u64) -> FileChange {
    FileChange {
        path: entry.path,
        old_hash: entry.old_hash,
        old_chars,
        new_hash: entry.new_hash,
        lines_changed: entry.lines_changed,
        eol: Some(entry.eol),
    }
}
