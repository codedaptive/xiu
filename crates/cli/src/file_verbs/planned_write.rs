/// A file verb's change worked out and not yet written: the answer's entry for the file, the whole new bytes, and
/// whether the write must create the file (`write` with base_hash `absent`, written with `files::create_atomic` so
/// a file that appeared meanwhile is not replaced).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlannedWrite {
    pub entry: edits::FileEntry,
    pub bytes: Vec<u8>,
    pub create: bool,
}
