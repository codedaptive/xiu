//! FileChange: one file a call changes or would change, with its hash before and after.

use super::RecordOp;
use serde::Serialize;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct FileChange {
    pub op: RecordOp,
    pub path: PathBuf,
    /// Some only for a Move.
    pub destination: Option<PathBuf>,
    /// None: the path is absent before.
    pub old_hash: Option<String>,
    /// None: the path is absent after.
    pub new_hash: Option<String>,
}
