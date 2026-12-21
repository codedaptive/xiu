use super::{file_answer, files_error_answer, refusal_kind_from_cause, Answer, Outcome, RefusalKind};
use crate::args::Verb;
use edits::EditSymbolRefusal;

pub fn edit_refusal_answer(verb: Verb, refusal: EditSymbolRefusal) -> Answer {
    match refusal {
        EditSymbolRefusal::Answer { cause, outcome, reason, candidates } => {
            let outcome = Outcome::from(outcome);
            let kind = match outcome {
                Outcome::Refused if !candidates.is_empty() => Some(RefusalKind::SymbolAmbiguous),
                Outcome::Refused | Outcome::Stale | Outcome::Unavailable => Some(refusal_kind_from_cause(cause)),
                _ => None,
            };
            Answer { kind, candidates, ..file_answer(verb, outcome, Vec::new(), Some(reason)) }
        }
        EditSymbolRefusal::Disk(error) => files_error_answer(verb, error),
    }
}
