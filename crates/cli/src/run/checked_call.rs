use crate::batch_verbs::BatchItemRequest;
use edits::{EditFileRequest, WriteRequest};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckedCall {
    Edit(edits::EditSymbolRequest),
    EditFile(EditFileRequest),
    Write(WriteRequest),
    Batch(Vec<BatchItemRequest>),
    Undo,
    Unavailable,
}
