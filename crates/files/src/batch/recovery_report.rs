//! RecoveryReport: the pending batch records recovery undid, and what stopped it, if anything did.

use super::Recovered;
use crate::FilesError;

#[derive(Debug)]
pub struct RecoveryReport {
    /// The pending records undone (or, in a plan, that would be) before the stop, in record order.
    pub recovered: Vec<Recovered>,
    /// What stopped recovery: a Refused (exit 1) or a Disk error (exit 5), its path relative to the root; None when
    /// every pending record was recovered.
    pub stopped: Option<FilesError>,
}
