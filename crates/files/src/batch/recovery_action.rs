//! RecoveryAction: what recovery did with a batch a killed run left pending; named "undone" in an answer.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecoveryAction {
    Undone,
}
