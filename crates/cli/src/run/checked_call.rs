use crate::batch_verbs::BatchItemRequest;
use edits::{EditFileRequest, WriteRequest};

/// A command whose arguments have been read, ready to run in the repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckedCall {
    EditFile(EditFileRequest),
    Write(WriteRequest),
    /// The items in the caller's order; their paths are checked when the batch runs.
    Batch(Vec<BatchItemRequest>),
    /// The batch id stays in the call's arguments.
    Undo,
    /// A symbol command while Ting does not answer the part it needs.
    Unavailable,
}
