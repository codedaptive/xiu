use crate::FileEntry;

/// A one-file change worked out and not yet written: the answer's entry for the file, the whole new bytes, the old
/// character count, whether the write must create the file (`write` with base_hash `absent`, written with
/// `files::create_atomic_within` so a file that appeared meanwhile is not replaced), and the parse check's note when
/// the check was not run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedWrite {
    pub entry: FileEntry,
    pub bytes: Vec<u8>,
    /// The file's characters before the change, `char_count` of the bytes read; 0 when it did not exist.
    pub old_chars: u64,
    pub create: bool,
    pub note: Option<String>,
}
