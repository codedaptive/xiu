use crate::answer::FileChange;

/// A batch worked out item by item and not yet written.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlannedBatch {
    /// What the files crate writes, in the caller's order.
    pub items: Vec<files::BatchItem>,
    /// The answer's file entries: one per item, two for a move (its source, then its destination).
    pub files: Vec<FileChange>,
    /// Every path the batch writes, moves' sources and destinations included, relative with forward slashes, for
    /// telling Ting.
    pub changed: Vec<String>,
    /// The parse checks' notes, joined with "; ", when a check was not run.
    pub note: Option<String>,
}
