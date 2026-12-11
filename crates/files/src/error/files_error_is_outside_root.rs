//! FilesError::is_outside_root: whether a Refused reason starts with the outside-root prefix.

use super::outside_root::OUTSIDE_ROOT;
use super::FilesError;

impl FilesError {
    /// True for a Refused whose reason starts with "outside the repository root: ", false for every other error.
    pub fn is_outside_root(&self) -> bool {
        matches!(self, Self::Refused { reason, .. } if reason.starts_with(OUTSIDE_ROOT))
    }
}
