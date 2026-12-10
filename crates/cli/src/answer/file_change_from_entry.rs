use super::FileChange;
use edits::FileEntry;

impl From<FileEntry> for FileChange {
    /// The edits crate's file entry as an answer's file: every field carried over, the line ending always known.
    fn from(entry: FileEntry) -> Self {
        FileChange {
            path: entry.path,
            old_hash: entry.old_hash,
            new_hash: entry.new_hash,
            lines_changed: entry.lines_changed,
            eol: Some(entry.eol),
        }
    }
}
