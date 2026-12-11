//! KeptOp: what a kept record did to one side of its change.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum KeptOp {
    /// The record deletes this path.
    Delete,
    /// The record moves this path away.
    MoveSource,
    /// The record moves a file to this path.
    MoveDestination,
    /// The record writes this path.
    Write,
}
