//! KeptSide: one side of a kept record: a path it names, whether that file is a link, and what the record did there.

use super::KeptOp;
use serde::Serialize;
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct KeptSide {
    /// Relative to the root, as the record names it.
    pub path: PathBuf,
    /// The record file names a link; a move's destination inherits it from its source.
    pub link: bool,
    pub op: KeptOp,
}
