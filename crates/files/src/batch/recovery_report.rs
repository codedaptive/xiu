//! RecoveryReport: the pending batch records recovery undid, those it kept whole because they name paths outside the
//! walls, and what stopped it, if anything did.

use super::{Kept, Recovered};
use crate::FilesError;

#[derive(Debug)]
pub struct RecoveryReport {
    /// The pending records undone (or, in a plan, that would be) before the stop, in record order.
    pub recovered: Vec<Recovered>,
    /// The pending records left whole because they name a path outside the walls given, each with its outside paths
    /// and every side, in record order; always empty without walls.
    pub kept: Vec<Kept>,
    /// What stopped recovery: a Refused (exit 1) or a Disk error (exit 5), its path relative to the root; None when
    /// every pending record was recovered or kept.
    pub stopped: Option<FilesError>,
}
