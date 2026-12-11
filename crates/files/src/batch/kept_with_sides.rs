//! Kept's constructor recovery uses, with every side of the record.

use super::{Kept, KeptSide};
use std::path::PathBuf;

impl Kept {
    /// Builds a Kept for the record `batch_id` with its outside-the-walls `paths` and every side of the record, the
    /// sides inside the walls included, all as recorded (relative to the root), in record order.
    pub fn with_sides(batch_id: impl Into<String>, paths: Vec<PathBuf>, sides: Vec<KeptSide>) -> Self {
        Self { batch_id: batch_id.into(), paths, sides }
    }
}
