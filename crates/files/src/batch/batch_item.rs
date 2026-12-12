//! BatchItem: one change a caller asks a batch to make, with the hash it expects the path to have now.

use std::path::PathBuf;

/// Paths are relative to the repository root. `old_hash` None means the path must be absent; only a Write takes None.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BatchItem {
    Write { path: PathBuf, old_hash: Option<String>, bytes: Vec<u8> },
    Move { path: PathBuf, destination: PathBuf, old_hash: Option<String> },
    Delete { path: PathBuf, old_hash: Option<String> },
}
