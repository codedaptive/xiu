//! BatchOutcome: what a batch, an undo or their plans changed or would change, and whether it was already done.

use crate::FileChange;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BatchOutcome {
    pub batch_id: String,
    pub files: Vec<FileChange>,
    /// True when nothing needed changing: a repeat of a finished batch, or an undo already undone.
    pub already_done: bool,
}
