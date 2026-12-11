//! plan_recovery_within: what recover_within would undo, what it would keep whole and where it would stop, checked
//! against the root, the walls and the disk, with nothing written or deleted.

use super::{undo_pending, RecoveryReport};
use crate::walls::Fence;
use std::path::Path;

/// `walls` is the CODETEAM_ZONE_WALLS value from the caller. The stop names its path relative to `root`.
pub fn plan_recovery_within(root: &Path, walls: Option<&str>) -> RecoveryReport {
    undo_pending(root, Some(Fence { walls }), true)
}
