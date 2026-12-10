//! Side: one path a batch record changed, its hash before and after, and the bytes to put back (None: absent).

use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Side {
    /// Relative to the repository root.
    pub(crate) path: PathBuf,
    pub(crate) old_hash: Option<String>,
    pub(crate) new_hash: Option<String>,
    pub(crate) old_bytes: Option<Vec<u8>>,
}
