use edits::EditFileRequest;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BatchItemRequest {
    Edit(edits::EditSymbolRequest),
    EditFile(EditFileRequest),
    MoveFile { path: String, destination: String, expected_hash: Option<String> },
    DeleteFile { path: String, expected_hash: Option<String> },
}
