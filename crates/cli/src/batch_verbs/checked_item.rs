use super::CheckedKind;
use std::path::PathBuf;

/// A batch item whose paths passed the checks, ready to plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedItem<'a> {
    /// Relative to the repository, with forward slashes.
    pub path: String,
    /// The absolute file to read.
    pub target: PathBuf,
    pub kind: CheckedKind<'a>,
}
