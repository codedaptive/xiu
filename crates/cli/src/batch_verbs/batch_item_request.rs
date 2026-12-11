use edits::EditFileRequest;

/// One item of a `batch` as the caller gave it, before its paths are checked: an `edit` (a symbol edit, which needs
/// Ting), an `edit_file`, a `move_file` or a `delete_file`. Paths are as given, relative to the repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BatchItemRequest {
    Edit,
    EditFile(EditFileRequest),
    /// `expected_hash` None: the source's current hash (a link's, `files::link_hash`) is used.
    MoveFile { path: String, destination: String, expected_hash: Option<String> },
    /// `expected_hash` None: the file's current hash (a link's, `files::link_hash`) is used.
    DeleteFile { path: String, expected_hash: Option<String> },
}
