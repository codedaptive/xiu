use super::{edits_refusal_kind, file_answer, files_error_answer, Answer, Outcome, RefusalKind};
use crate::args::Verb;
use edits::EditSymbolRefusal;

pub fn edit_refusal_answer(verb: Verb, refusal: EditSymbolRefusal) -> Answer {
    match refusal {
        EditSymbolRefusal::Answer { outcome, reason, candidates, .. } => {
            let outcome = Outcome::from(outcome);
            let kind = match outcome {
                Outcome::Refused if candidates.is_empty() => Some(edits_refusal_kind(&reason)),
                Outcome::Refused => Some(RefusalKind::SymbolAmbiguous),
                _ => None,
            };
            Answer { kind, candidates, ..file_answer(verb, outcome, Vec::new(), Some(reason)) }
        }
        EditSymbolRefusal::Disk(error) => files_error_answer(verb, error),
    }
}
