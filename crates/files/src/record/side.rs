//! Side: one path a batch record changed, its hash before and after, and what to put back: bytes, a symlink, or
//! nothing (absent).

use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Side {
    /// Relative to the repository root.
    pub(crate) path: PathBuf,
    pub(crate) old_hash: Option<String>,
    pub(crate) new_hash: Option<String>,
    pub(crate) old_bytes: Option<Vec<u8>>,
    /// The target text of a symlink to put back at `path`; None when the side puts back bytes or nothing.
    pub(crate) link: Option<PathBuf>,
    /// The hashes are of a symlink's own target text, so the side is observed without following a link.
    pub(crate) link_hashed: bool,
}
