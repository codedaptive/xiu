//! Kept: a pending batch record walled recovery left whole because it names paths outside the walls.

use super::KeptSide;
use serde::Serialize;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Kept {
    pub batch_id: String,
    /// The record's paths and destinations outside the walls, as recorded (relative to the root), in record order.
    pub paths: Vec<PathBuf>,
    /// Every side of the kept record, the sides inside the walls included, in record order.
    pub sides: Vec<KeptSide>,
}
