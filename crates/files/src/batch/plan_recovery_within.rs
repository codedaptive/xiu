use super::{undo_pending, RecoveryReport};
use crate::disk::RealDisk;
use crate::walls::Fence;
use std::path::Path;

pub fn plan_recovery_within(root: &Path, walls: Option<&str>) -> RecoveryReport {
    undo_pending(&RealDisk, root, Fence { walls }, true)
}
