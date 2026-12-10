/// One file a command changed, or would change on a dry run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileChange {
    /// The file's path, relative to the repository.
    pub path: String,
    /// The file's hash before the change; None when the file did not exist.
    pub old_hash: Option<String>,
    /// The file's hash after the change; None when the file is gone or nothing was written.
    pub new_hash: Option<String>,
    /// The line numbers the change touched.
    pub lines_changed: Vec<usize>,
    /// The file's line ending, when known.
    pub eol: Option<String>,
}
