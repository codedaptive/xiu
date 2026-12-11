//! KeptOp: what a kept record did to one side of its change.

use serde::Serialize;

/// Serialised in snake_case: `delete`, `move_source`, `move_destination`, `write`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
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
