//! BatchRecord: the file `.xiu/batches/<batch_id>.json` that makes a batch whole or undoable.

use super::{BatchState, RecordFile};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BatchRecord {
    pub batch_id: String,
    pub state: BatchState,
    pub files: Vec<RecordFile>,
}
