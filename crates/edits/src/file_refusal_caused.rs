use crate::{FileRefusal, Outcome, RefusalCause};

impl FileRefusal {
    pub fn caused(cause: RefusalCause, outcome: Outcome, reason: impl Into<String>) -> Self {
        Self { cause, outcome, reason: reason.into() }
    }
}
