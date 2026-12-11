//! recover_within: undo every batch a killed run left pending, inside the root and walls, so the repository is back
//! as it was before each.

use super::{undo_pending, RecoveryReport};
use crate::walls::Fence;
use std::path::Path;

/// As recover_report, but every file a record names is resolved through its symlinks and held to the canonical root
/// and the walls before any is touched, and temps are swept beside a link's target too. A record naming a path
/// outside the walls, with every side inside the root, is kept whole and listed in `kept`, and recovery goes on.
/// Stops at the first record it cannot recover; the records undone before it stay undone and are listed. `walls` is
/// the CODETEAM_ZONE_WALLS value from the caller. The stop names its path relative to `root`.
pub fn recover_within(root: &Path, walls: Option<&str>) -> RecoveryReport {
    undo_pending(root, Some(Fence { walls }), false)
}
