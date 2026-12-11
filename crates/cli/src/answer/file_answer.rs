use super::{next_step, Answer, FileChange, Outcome};
use crate::args::Verb;

/// The answer edit-file and write give: their outcome, the files, an optional reason, and the outcome's next step.
/// No batch, no candidates, nothing recovered or kept; tokens saved are counted later, when the answer is printed.
pub fn file_answer(verb: Verb, outcome: Outcome, files: Vec<FileChange>, reason: Option<String>) -> Answer {
    Answer {
        verb,
        outcome,
        files,
        batch_id: None,
        reason,
        candidates: Vec::new(),
        recovered: Vec::new(),
        kept: Vec::new(),
        next: next_step(outcome).to_string(),
        tokens_saved: 0,
        repeated: false,
    }
}
