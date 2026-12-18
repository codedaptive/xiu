use crate::{FileRefusal, Outcome};

impl FileRefusal {
    pub fn new(outcome: Outcome, reason: impl Into<String>) -> Self {
        Self { outcome, reason: reason.into() }
    }
}
