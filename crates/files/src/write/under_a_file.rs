//! under_a_file: the reason the `_within` checks give when a parent of the path is not a folder.

/// The reason every check gives when a parent of the path is a file or a symlink rather than a folder.
pub(crate) const UNDER_A_FILE: &str = "is under a file, not a folder";
