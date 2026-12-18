use crate::{Candidate, EditSymbolRefusal, Outcome};

impl EditSymbolRefusal {
    pub fn answer(outcome: Outcome, reason: impl Into<String>, candidates: Vec<Candidate>) -> Self {
        Self::Answer { outcome, reason: reason.into(), candidates }
    }
}
