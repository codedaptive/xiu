use edits::LinesChanged;
use files::Eol;

/// One file a command changed, or would change on a dry run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileChange {
    /// The file's path, relative to the repository, with forward slashes.
    pub path: String,
    /// The file's hash before the change; None when the file did not exist.
    pub old_hash: Option<String>,
    /// The file's length in characters before the change; 0 when it did not exist. The tokens-saved baseline.
    pub old_chars: u64,
    /// The file's hash after the change, or the hash it would have on a dry run; None when the file is gone.
    pub new_hash: Option<String>,
    /// The first and last line of the new file the change touched, 1-based; empty when it touched none.
    pub lines_changed: LinesChanged,
    /// The line ending of the file as written, when known.
    pub eol: Option<Eol>,
}
