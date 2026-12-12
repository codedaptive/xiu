use crate::LinesChanged;
use files::Eol;
use serde::Serialize;

/// One file's entry in the answer's `files` (SPEC-xiu-surface, Answer). Every key is always in the JSON:
/// `old_hash` is null when the file did not exist before the call; `new_hash` is in every written file's entry so
/// the next call can pass it as `base_hash`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FileEntry {
    pub path: String,
    pub old_hash: Option<String>,
    pub new_hash: Option<String>,
    pub lines_changed: LinesChanged,
    pub eol: Eol,
}
