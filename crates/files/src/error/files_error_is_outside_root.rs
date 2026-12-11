//! FilesError::is_outside_root: whether a Refused reason starts with the outside-root prefix.

use super::FilesError;

/// The prefix of the reason outside_root builds; is_outside_root reads it.
pub(crate) const OUTSIDE_ROOT: &str = "outside the repository root: ";

impl FilesError {
    /// True for a Refused whose reason starts with "outside the repository root: ", false for every other error.
    pub fn is_outside_root(&self) -> bool {
        matches!(self, Self::Refused { reason, .. } if reason.starts_with(OUTSIDE_ROOT))
    }
}
