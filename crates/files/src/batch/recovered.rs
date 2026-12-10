//! Recovered: one pending batch recovery acted on, what it did, and the files it put back.

use super::RecoveryAction;
use serde::Serialize;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Recovered {
    pub batch_id: String,
    pub action: RecoveryAction,
    /// Relative to the repository root.
    pub files: Vec<PathBuf>,
}
