//! recover_within: undo every batch a killed run left pending, inside the root and walls, so the repository is back
//! as it was before each.

use super::{recover_all, relative_error, Recovered};
use crate::walls::Fence;
use crate::FilesError;
use std::path::Path;

/// As recover, but every file a record names is resolved through its symlinks and held to the canonical root and
/// the walls before any is touched, and temps are swept beside a link's target too. Stops at the first record it
/// must refuse; records before it are already recovered. `walls` is the CODETEAM_ZONE_WALLS value from the caller.
/// An error names its path relative to `root`.
pub fn recover_within(root: &Path, walls: Option<&str>) -> Result<Vec<Recovered>, FilesError> {
    recover_all(root, Some(Fence { walls }), false).map_err(|error| relative_error(root, error))
}
