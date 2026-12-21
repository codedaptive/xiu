use crate::cause_for_outcome::cause_for_outcome;
use crate::{FileRefusal, Outcome};

impl FileRefusal {
    pub fn new(outcome: Outcome, reason: impl Into<String>) -> Self {
        Self::caused(cause_for_outcome(outcome), outcome, reason)
    }
}
