use crate::{Candidate, EditSymbolRefusal, Outcome, RefusalCause};

impl EditSymbolRefusal {
    pub fn caused(
        cause: RefusalCause,
        outcome: Outcome,
        reason: impl Into<String>,
        candidates: Vec<Candidate>,
    ) -> Self {
        Self::Answer { cause, outcome, reason: reason.into(), candidates }
    }
}
