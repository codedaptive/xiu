//! Kept's constructor.

use super::Kept;
use std::path::PathBuf;

impl Kept {
    /// Builds a Kept in a test, for the record `batch_id` with its outside-the-walls `paths`, as recorded (relative
    /// to the root), in record order; its `sides` is empty, meaning none were given.
    pub fn new(batch_id: impl Into<String>, paths: Vec<PathBuf>) -> Self {
        Self { batch_id: batch_id.into(), paths, sides: vec![] }
    }
}
