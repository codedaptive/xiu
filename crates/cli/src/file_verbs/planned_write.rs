/// A file verb's change worked out and not yet written: the answer's entry for the file, the whole new bytes, the
/// file's size before the change, and whether the write must create the file (`write` with base_hash `absent`,
/// written with `files::create_atomic` so a file that appeared meanwhile is not replaced).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedWrite {
    pub entry: edits::FileEntry,
    pub bytes: Vec<u8>,
    /// The file's characters before the change, `char_count` of the bytes read; 0 when it did not exist.
    pub old_chars: u64,
    pub create: bool,
}
