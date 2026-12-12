use crate::answer::{file_answer, files_error_answer, Answer};
use crate::args::Verb;
use edits::EditSymbolRefusal;

pub fn edit_refusal_answer(verb: Verb, refusal: EditSymbolRefusal) -> Answer {
    match refusal {
        EditSymbolRefusal::Answer { outcome, reason, candidates } => {
            let mut answer = file_answer(verb, outcome.into(), Vec::new(), Some(reason));
            answer.candidates = candidates;
            answer
        }
        EditSymbolRefusal::Disk(error) => files_error_answer(verb, error),
    }
}
