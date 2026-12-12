//! TargetOp: which `_within` write form a target check answers for.

/// The form whose answers `check_target` reproduces.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetOp {
    /// Matches `write_atomic_within`: a final symlink is followed and a dangling one is refused.
    Write,
    /// Matches `create_atomic_within`: a final symlink is never followed; any link at the path is Exists.
    Create,
    /// Matches `delete_file_within`: a final symlink is checked at its own location, never followed.
    Delete,
}
