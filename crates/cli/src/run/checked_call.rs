use crate::batch_verbs::BatchItemRequest;
use edits::{EditFileRequest, WriteRequest};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckedCall {
    Edit(edits::EditSymbolRequest),
    Rename(crate::symbol_verbs::RenameRequest),
    Move(crate::symbol_verbs::MoveRequest),
    Inline(crate::symbol_verbs::InlineRequest),
    Delete(crate::symbol_verbs::DeleteRequest),
    EditFile(EditFileRequest),
    Write(WriteRequest),
    Batch(Vec<BatchItemRequest>),
    Undo,
    Unavailable,
}
