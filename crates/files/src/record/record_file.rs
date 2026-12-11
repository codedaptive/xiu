//! RecordFile: one file in a batch record, with what it held before so the batch can be put back.

use super::RecordOp;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordFile {
    pub op: RecordOp,
    /// Relative to the repository root.
    pub path: PathBuf,
    /// Some only for a Move: where the file went.
    pub destination: Option<PathBuf>,
    /// Lowercase hex of the old bytes; None when the path was absent.
    pub old_content: Option<String>,
    /// None: the path was absent before (a create).
    pub old_hash: Option<String>,
    /// None: the path is absent after (a delete, or a move's source).
    pub new_hash: Option<String>,
    /// The link's target text as readlink gives it; Some only for a Delete or Move of a symlink, whose old_hash is
    /// then link_hash of this text and whose new_hash is None. Left out of the JSON when None, so a regular file's
    /// record is unchanged.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<PathBuf>,
}
