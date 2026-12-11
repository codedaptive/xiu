//! plan_recovery_within: what recover_within would undo, checked against the root, the walls and the disk, with
//! nothing written or deleted.

use super::{recover_all, relative_error, Recovered};
use crate::walls::Fence;
use crate::FilesError;
use std::path::Path;

/// `walls` is the CODETEAM_ZONE_WALLS value from the caller. An error names its path relative to `root`.
pub fn plan_recovery_within(root: &Path, walls: Option<&str>) -> Result<Vec<Recovered>, FilesError> {
    recover_all(root, Some(Fence { walls }), true).map_err(|error| relative_error(root, error))
}
