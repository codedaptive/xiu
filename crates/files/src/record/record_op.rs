//! RecordOp: what a batch did to one file; named "write", "move" or "delete" in a record and an answer.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecordOp {
    Write,
    Move,
    Delete,
}
