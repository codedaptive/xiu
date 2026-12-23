use super::{undo_pending, RecoveryReport};
use crate::disk::Disk;
use crate::walls::Fence;
use std::path::Path;

pub fn plan_recovery_on(disk: &dyn Disk, root: &Path, walls: Option<&str>) -> RecoveryReport {
    undo_pending(disk, root, Fence { walls }, true)
}
