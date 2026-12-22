use crate::cause_for_outcome::cause_for_outcome;
use crate::{Candidate, EditSymbolRefusal, Outcome};

impl EditSymbolRefusal {
    pub fn answer(outcome: Outcome, reason: impl Into<String>, candidates: Vec<Candidate>) -> Self {
        Self::caused(cause_for_outcome(outcome), outcome, reason, candidates)
    }
}
