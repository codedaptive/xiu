//! RecoveryReport's constructor.

use super::{Kept, Recovered, RecoveryReport};
use crate::FilesError;

impl RecoveryReport {
    /// Builds a RecoveryReport from the records recovered, the records kept and what stopped recovery, if anything.
    pub fn new(recovered: Vec<Recovered>, kept: Vec<Kept>, stopped: Option<FilesError>) -> Self {
        Self { recovered, kept, stopped }
    }
}
